from http.server import BaseHTTPRequestHandler
import ipaddress, json, os, re, socket, time
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from urllib.parse import quote

try:
    import httpx
    HAS_HTTPX = True
except ImportError:
    HAS_HTTPX = False

try:
    import dns.resolver
    import dns.exception
    HAS_DNS = True
except ImportError:
    HAS_DNS = False

DOMAIN_RE = re.compile(r'^(?:[a-z0-9](?:[a-z0-9\-]{0,61}[a-z0-9])?\.)+[a-z]{2,}$')
TIMEOUT = 5.0
MAX_SIZE = 1_048_576
MAX_REDIRECTS = 3
_RATE_CLEANUP_INTERVAL = 300.0
_last_cleanup = [0.0]
_rate: dict = defaultdict(list)
RATE_LIMIT = 20
RATE_WINDOW = 60.0

_PRIVATE_NETS = [ipaddress.ip_network(n) for n in (
    '0.0.0.0/8', '10.0.0.0/8', '100.64.0.0/10', '127.0.0.0/8',
    '169.254.0.0/16', '172.16.0.0/12', '192.0.0.0/24', '192.0.2.0/24',
    '192.168.0.0/16', '192.88.99.0/24', '198.18.0.0/15',
    '198.51.100.0/24', '203.0.113.0/24', '224.0.0.0/4', '240.0.0.0/4',
    '255.255.255.255/32', '::/128', '::1/128', '::ffff:0:0/96',
    '64:ff9b::/96', 'fc00::/7', 'fe80::/10', 'ff00::/8',
)]
_BLOCKED_HOSTS = frozenset({
    'localhost', 'metadata.google.internal', 'metadata.internal',
})


def _check_rate(ip: str) -> bool:
    now = time.monotonic()
    if now - _last_cleanup[0] > _RATE_CLEANUP_INTERVAL:
        expired = [k for k, v in list(_rate.items())
                   if not any(now - t < RATE_WINDOW for t in v)]
        for k in expired:
            del _rate[k]
        _last_cleanup[0] = now
    window = [t for t in _rate[ip] if now - t < RATE_WINDOW]
    _rate[ip] = window
    if len(window) >= RATE_LIMIT:
        return False
    _rate[ip].append(now)
    return True


def _is_safe_ip(addr: str) -> bool:
    try:
        ip = ipaddress.ip_address(addr)
        return not any(ip in net for net in _PRIVATE_NETS)
    except ValueError:
        return False


def _resolve_a(domain: str) -> list:
    try:
        if HAS_DNS:
            ans = dns.resolver.resolve(domain, 'A', lifetime=4.0)
            return [str(r) for r in ans]
        else:
            info = socket.getaddrinfo(domain, None, socket.AF_INET)
            return list({r[4][0] for r in info})
    except Exception:
        return []


def _resolve_aaaa(domain: str) -> list:
    try:
        if HAS_DNS:
            ans = dns.resolver.resolve(domain, 'AAAA', lifetime=4.0)
            return [str(r) for r in ans]
        else:
            info = socket.getaddrinfo(domain, None, socket.AF_INET6)
            return list({r[4][0] for r in info})
    except Exception:
        return []


def _dns_records(domain: str, a_ips: list, aaaa_ips: list) -> dict:
    rec: dict = {}
    if a_ips:
        rec['A'] = a_ips
    if aaaa_ips:
        rec['AAAA'] = aaaa_ips
    if not HAS_DNS:
        return rec

    def _q(rtype: str) -> list:
        try:
            ans = dns.resolver.resolve(domain, rtype, lifetime=4.0)
            if rtype == 'MX':
                return [str(r.exchange).rstrip('.') for r in ans]
            if rtype == 'SOA':
                r = ans[0]
                return [str(r.mname).rstrip('.')]
            return [r.to_text().strip('"') for r in ans]
        except Exception:
            return []

    with ThreadPoolExecutor(max_workers=4) as ex:
        futs = {t: ex.submit(_q, t) for t in ('MX', 'NS', 'TXT', 'SOA', 'CNAME')}
        deadline = time.monotonic() + 6.0
        for t, fut in futs.items():
            remaining = max(0.1, deadline - time.monotonic())
            try:
                result = fut.result(timeout=remaining)
                if result:
                    rec[t] = result
            except Exception:
                pass

    return rec


def _check_reachable(ips: list) -> bool:
    for ip in ips[:2]:
        if not _is_safe_ip(ip):
            continue
        for port in (443, 80):
            try:
                s = socket.create_connection((ip, port), timeout=4.0)
                s.close()
                return True
            except OSError:
                pass
    return False


def _rdap(domain: str):
    if not HAS_HTTPX:
        return None
    try:
        with httpx.Client(timeout=8.0, follow_redirects=True,
                          max_redirects=MAX_REDIRECTS) as client:
            r = client.get(
                f'https://rdap.org/domain/{quote(domain, safe="")}',
                headers={'Accept': 'application/rdap+json,application/json'},
            )
            if r.status_code == 200 and len(r.content) <= MAX_SIZE:
                return r.json()
    except Exception:
        pass
    return None


def _ip_info(ip: str):
    if not ip or not _is_safe_ip(ip) or not HAS_HTTPX:
        return None
    try:
        with httpx.Client(timeout=5.0, follow_redirects=False) as client:
            r = client.get(f'https://ipapi.co/{ip}/json/')
            if r.status_code == 200 and len(r.content) <= MAX_SIZE:
                return r.json()
    except Exception:
        pass
    return None


def _tld_check(name: str, tld: str) -> str:
    if not HAS_DNS:
        return 'unknown'
    try:
        dns.resolver.resolve(name + tld, 'A', lifetime=3.0)
        return 'registered'
    except dns.resolver.NXDOMAIN:
        return 'no_dns'
    except Exception:
        return 'unknown'


def _tld_checks_parallel(domain: str) -> dict:
    parts = domain.split('.')
    base_name = parts[-2] if len(parts) >= 2 else parts[0]
    current_tld = '.' + parts[-1] if len(parts) >= 2 else ''
    check_tlds = ['.com', '.net', '.org', '.io', '.co',
                  '.info', '.dev', '.app', '.xyz', '.online']

    results = {}
    with ThreadPoolExecutor(max_workers=10) as ex:
        futs = {}
        for tld in check_tlds:
            if tld != current_tld:
                futs[ex.submit(_tld_check, base_name, tld)] = base_name + tld
        deadline = time.monotonic() + 8.0
        for fut, name in futs.items():
            remaining = max(0.1, deadline - time.monotonic())
            try:
                results[name] = fut.result(timeout=remaining)
            except Exception:
                results[name] = 'unknown'
    return results


def scan_domain(domain: str) -> dict:
    if domain in _BLOCKED_HOSTS:
        return {'error': 'blocked', 'reason': 'blocked host'}

    # Resolve A and AAAA first — required for SSRF safety
    a_ips = _resolve_a(domain)
    aaaa_ips = _resolve_aaaa(domain)

    for addr in a_ips + aaaa_ips:
        if not _is_safe_ip(addr):
            return {'error': 'blocked', 'reason': 'private IP'}

    ip = a_ips[0] if a_ips else None
    all_ips = a_ips + aaaa_ips
    dns_error = not all_ips

    deadline = time.monotonic() + 10.0

    def _remaining():
        return max(0.1, deadline - time.monotonic())

    with ThreadPoolExecutor(max_workers=5) as ex:
        fut_dns      = ex.submit(_dns_records, domain, a_ips, aaaa_ips)
        fut_rdap     = ex.submit(_rdap, domain)
        fut_ip_info  = ex.submit(_ip_info, ip)
        fut_reach    = ex.submit(_check_reachable, all_ips)
        fut_tlds     = ex.submit(_tld_checks_parallel, domain)

        dns_rec = {}
        try:
            dns_rec = fut_dns.result(timeout=_remaining()) or {}
        except Exception:
            pass

        rdap_data = None
        try:
            rdap_data = fut_rdap.result(timeout=_remaining())
        except Exception:
            pass

        ip_info_data = None
        try:
            ip_info_data = fut_ip_info.result(timeout=_remaining())
        except Exception:
            pass

        reachable = False
        try:
            reachable = fut_reach.result(timeout=_remaining()) or False
        except Exception:
            pass

        tld_results = {}
        try:
            tld_results = fut_tlds.result(timeout=_remaining()) or {}
        except Exception:
            pass

    if not dns_rec.get('A') and not dns_rec.get('AAAA') and not all_ips:
        dns_error = True

    return {
        'dns': dns_rec,
        'rdap': rdap_data,
        'ip': ip,
        'ip_info': ip_info_data,
        'reachable': reachable,
        'tlds': tld_results,
        'dns_error': dns_error,
    }


class handler(BaseHTTPRequestHandler):
    def do_POST(self):
        client_ip = (
            self.headers.get('X-Forwarded-For') or
            self.client_address[0] or ''
        ).split(',')[0].strip()

        if not _check_rate(client_ip):
            self._send(429, {'error': 'Too many requests'})
            return

        origin = self.headers.get('Origin', '')
        allowed = os.environ.get('ALLOWED_ORIGIN', 'https://agamotto-osint.vercel.app')
        if origin and origin != allowed:
            self._send(403, {'error': 'Forbidden'})
            return

        if 'application/json' not in self.headers.get('Content-Type', ''):
            self._send(415, {'error': 'Content-Type must be application/json'})
            return

        cl_raw = self.headers.get('Content-Length')
        if cl_raw is None:
            self._send(411, {'error': 'Content-Length required'})
            return
        try:
            length = int(cl_raw)
        except ValueError:
            self._send(400, {'error': 'Invalid Content-Length'})
            return
        if length < 0:
            self._send(400, {'error': 'Invalid Content-Length'})
            return
        if length > 2048:
            self._send(413, {'error': 'Request body too large'})
            return

        try:
            raw = self.rfile.read(min(length, 2048)) if length else b'{}'
            body = json.loads(raw)
        except Exception:
            self._send(400, {'error': 'Invalid JSON'})
            return

        if not isinstance(body, dict):
            self._send(400, {'error': 'Body must be a JSON object'})
            return

        domain_raw = body.get('domain', '')
        if not isinstance(domain_raw, str):
            self._send(400, {'error': 'Missing domain'})
            return

        domain = domain_raw.strip().lower()
        if not domain or '/' in domain or '..' in domain or len(domain) > 253:
            self._send(400, {'error': 'Invalid domain'})
            return
        if not DOMAIN_RE.fullmatch(domain):
            self._send(400, {'error': 'Invalid domain'})
            return

        result = scan_domain(domain)
        if result.get('error') == 'blocked':
            self._send(403, result)
            return

        self._send(200, result)

    def do_OPTIONS(self):
        self.send_response(204)
        self._cors()
        self.send_header('Access-Control-Allow-Headers', 'Content-Type')
        self.end_headers()

    def _send(self, code: int, data: dict) -> None:
        body = json.dumps(data).encode()
        self.send_response(code)
        self.send_header('Content-Type', 'application/json')
        self._cors()
        self.send_header('Content-Length', str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def _cors(self) -> None:
        origin = self.headers.get('Origin', '')
        allowed = os.environ.get('ALLOWED_ORIGIN', 'https://agamotto-osint.vercel.app')
        if origin == allowed:
            self.send_header('Access-Control-Allow-Origin', allowed)
            self.send_header('Vary', 'Origin')
        self.send_header('Access-Control-Allow-Methods', 'POST, OPTIONS')

    def log_message(self, fmt, *args):
        pass
