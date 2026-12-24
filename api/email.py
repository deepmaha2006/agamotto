from http.server import BaseHTTPRequestHandler
from urllib.parse import parse_qs, urlparse, quote
import asyncio, hashlib, json, os, re, socket, time
from collections import defaultdict

try:
    import httpx
    HAS_HTTPX = True
except ImportError:
    HAS_HTTPX = False

TIMEOUT = 7.0
EMAIL_RE = re.compile(r"^[A-Za-z0-9!#$%&'*+=?^_`{|}~.-]{1,64}@[A-Za-z0-9]([A-Za-z0-9.-]{0,250})\.[A-Za-z]{2,}$")
_RATE_CLEANUP_INTERVAL = 300.0
_last_cleanup = [0.0]
_rate: dict = defaultdict(list)
RATE_LIMIT = 20
RATE_WINDOW = 60.0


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


def _md5(s: str) -> str:
    return hashlib.md5(s.encode()).hexdigest()


async def _get(client, url, **kw) -> tuple[int, dict]:
    try:
        r = await client.get(url, timeout=TIMEOUT, **kw)
        if len(r.content) > 1_048_576:
            return r.status_code, {}
        try:
            return r.status_code, r.json()
        except Exception:
            return r.status_code, {}
    except Exception:
        return 0, {}


async def scan_email(email: str) -> dict:
    at = email.index("@")
    user = email[:at]
    domain = email[at + 1:]
    email_hash = _md5(email.lower().strip())

    confirmed = []
    validation = {}

    async with httpx.AsyncClient(
        follow_redirects=True,
        max_redirects=3,
        headers={"User-Agent": "Mozilla/5.0 OSINT/1.0"},
        timeout=TIMEOUT,
    ) as client:
        hibp_key = os.environ.get("HIBP_API_KEY", "")
        coros = [
            _get(client, f"https://en.gravatar.com/{email_hash}.json"),
            _get(client, f"https://api.github.com/search/users?q={quote(email, safe='')}+in:email",
                 headers={"Accept": "application/vnd.github.v3+json"}),
            _get(client, f"https://api.github.com/search/commits?q=author-email:{quote(email, safe='')}&per_page=3",
                 headers={"Accept": "application/vnd.github.cloak-preview+json"}),
            _get(client, f"https://keybase.io/_/api/1.0/user/lookup.json?emails={quote(email, safe='')}"),
            _get(client, f"https://keys.openpgp.org/vks/v1/by-email/{quote(email, safe='')}"),
            _get(client, f"https://api.xposedornot.com/v1/check-email/{quote(email, safe='')}"),
            _get(client, f"https://api.mailcheck.ai/email/{quote(email, safe='')}"),
        ]
        if hibp_key:
            coros.append(_get(
                client,
                f"https://haveibeenpwned.com/api/v3/breachedaccount/{quote(email, safe='')}?truncateResponse=false",
                headers={"hibp-api-key": hibp_key, "user-agent": "OSINT/1.0"},
            ))
        tasks = await asyncio.gather(*coros)

    g_code, g_data   = tasks[0]
    gh_code, gh_data  = tasks[1]
    ghc_code, ghc_data = tasks[2]  # commit search
    kb_code, kb_data  = tasks[3]
    pgp_code, pgp_data = tasks[4]
    xon_code, xon_data = tasks[5]
    mc_code, mc_data  = tasks[6]
    hibp_code, hibp_data = tasks[7] if len(tasks) > 7 else (0, {})

    # Gravatar
    if g_code == 200 and g_data.get("entry"):
        entry = g_data["entry"][0]
        confirmed.append({
            "name": "Gravatar",
            "cat": "SOCIAL",
            "url": entry.get("profileUrl") or f"https://gravatar.com/{email_hash}",
            "note": "Profile linked to this email",
        })

    # GitHub user search (email in public profile)
    seen_gh_logins: set = set()
    if gh_code == 200 and gh_data.get("items"):
        for item in gh_data["items"]:
            login = item.get("login", "")
            seen_gh_logins.add(login.lower())
            confirmed.append({
                "name": "GitHub",
                "cat": "CODE",
                "url": item.get("html_url"),
                "note": f"Account @{login} has this email in their public profile",
            })

    # GitHub commit search by author-email (finds users who used this email in commits)
    if ghc_code == 200 and ghc_data.get("items"):
        for item in ghc_data["items"]:
            author = (item.get("author") or {})
            login = author.get("login", "")
            if login and login.lower() not in seen_gh_logins:
                seen_gh_logins.add(login.lower())
                confirmed.append({
                    "name": "GitHub",
                    "cat": "CODE",
                    "url": author.get("html_url") or f"https://github.com/{login}",
                    "note": f"Account @{login} authored commits with this email",
                })

    # Keybase
    if kb_code == 200 and kb_data.get("them"):
        them = kb_data["them"]
        if isinstance(them, list) and them and them[0]:
            kb_user = them[0]
            uname = (kb_user.get("basics") or {}).get("username", "")
        elif isinstance(them, dict):
            uname = (them.get("basics") or {}).get("username", "")
        else:
            uname = ""
        if uname:
            confirmed.append({
                "name": "Keybase",
                "cat": "SOCIAL",
                "url": f"https://keybase.io/{uname}",
                "note": f"Account @{uname} linked to this email",
            })

    # OpenPGP WKD
    if pgp_code == 200:
        confirmed.append({
            "name": "OpenPGP (keys.openpgp.org)",
            "cat": "SECURITY",
            "url": f"https://keys.openpgp.org/search?q={quote(email, safe='')}",
            "note": "PGP public key registered for this email",
        })

    # XposedOrNot — appears in breach data
    if xon_code == 200 and xon_data:
        breaches = xon_data.get("breaches", xon_data.get("BreachMetrics"))
        if breaches:
            count = len(breaches) if isinstance(breaches, list) else "some"
            confirmed.append({
                "name": "XposedOrNot (breach data)",
                "cat": "SECURITY",
                "url": f"https://xposedornot.com/xposed/{quote(email, safe='')}",
                "note": f"Appears in {count} breach dataset(s) — this is NOT a registered account",
                "is_breach": True,
            })

    # HIBP — appears in breach data (keyed, more authoritative)
    if hibp_code == 200 and isinstance(hibp_data, list) and hibp_data:
        names = ", ".join(b.get("Name", "?") for b in hibp_data[:5])
        confirmed.append({
            "name": "HaveIBeenPwned (breach data)",
            "cat": "SECURITY",
            "url": f"https://haveibeenpwned.com/account/{quote(email, safe='')}",
            "note": f"Appears in {len(hibp_data)} breach(es): {names} — NOT a registered account",
            "is_breach": True,
        })

    # MailCheck — validation info, NOT an account confirmation
    if mc_code == 200 and mc_data:
        validation["mailcheck"] = {
            "disposable": mc_data.get("disposable", False),
            "mx": mc_data.get("mx", False),
            "alias": mc_data.get("alias", False),
        }

    # Own MX / syntax check (replaces dead EVA)
    null_mx = False
    try:
        import dns.resolver  # type: ignore
        try:
            answers = dns.resolver.resolve(domain, "MX", lifetime=4)
            mx_list = list(answers)
            # Null MX per RFC 7505: single record with preference 0, exchange "."
            if len(mx_list) == 1 and str(mx_list[0].exchange).rstrip('.') == '':
                has_mx = False
                null_mx = True
            else:
                has_mx = len(mx_list) > 0
        except Exception:
            has_mx = False
    except ImportError:
        # dnspython not installed — do a socket-level check for A/CNAME at minimum
        try:
            socket.getaddrinfo(domain, None, socket.AF_INET)
            has_mx = None  # unknown — domain resolves but MX not checked
        except Exception:
            has_mx = False

    # Disposable domain list (small static set for common providers)
    DISPOSABLE_DOMAINS = {"mailinator.com", "guerrillamail.com", "10minutemail.com",
                          "tempmail.com", "throwam.com", "yopmail.com", "dispostable.com"}
    is_disposable = domain.lower() in DISPOSABLE_DOMAINS
    validation["mx"] = {
        "has_mx": has_mx,
        "null_mx": null_mx,
        "is_disposable": is_disposable,
        "domain": domain,
    }

    return {
        "confirmed": confirmed,
        "validation": validation,
        "user": user,
        "domain": domain,
    }


class handler(BaseHTTPRequestHandler):
    def do_POST(self):
        ip = (self.headers.get("X-Forwarded-For") or self.client_address[0] or "").split(",")[0].strip()
        if not _check_rate(ip):
            self._send(429, {"error": "Too many requests"})
            return
        origin = self.headers.get("Origin", "")
        allowed = os.environ.get("ALLOWED_ORIGIN", "https://agamotto-osint.vercel.app")
        if origin and origin != allowed:
            self._send(403, {"error": "Forbidden"})
            return
        ct = self.headers.get("Content-Type", "")
        if "application/json" not in ct:
            self._send(415, {"error": "Content-Type must be application/json"})
            return
        cl_raw = self.headers.get("Content-Length")
        if cl_raw is None:
            self._send(411, {"error": "Content-Length required"})
            return
        try:
            length = int(cl_raw)
        except ValueError:
            self._send(400, {"error": "Invalid Content-Length"})
            return
        if length < 0:
            self._send(400, {"error": "Invalid Content-Length"})
            return
        if length > 2048:
            self._send(413, {"error": "Request body too large"})
            return
        try:
            raw = self.rfile.read(min(length, 2048)) if length else b"{}"
            body = json.loads(raw)
        except Exception:
            self._send(400, {"error": "Invalid JSON"})
            return
        if not isinstance(body, dict):
            self._send(400, {"error": "Body must be a JSON object"})
            return
        eval_ = body.get("email") or body.get("e")
        if not isinstance(eval_, str):
            self._send(400, {"error": "Invalid email address"})
            return
        email = eval_.strip().lower()
        if not email or "/" in email or ".." in email or not EMAIL_RE.fullmatch(email):
            self._send(400, {"error": "Invalid email address"})
            return
        if not HAS_HTTPX:
            self._send(500, {"error": "Server error"})
            return
        result = asyncio.run(scan_email(email))
        self._send(200, result)

    def do_OPTIONS(self):
        self.send_response(204)
        self._cors()
        self.send_header("Access-Control-Allow-Headers", "Content-Type")
        self.end_headers()

    def _send(self, code, data):
        body = json.dumps(data).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self._cors()
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def _cors(self):
        origin = self.headers.get("Origin", "")
        allowed = os.environ.get("ALLOWED_ORIGIN", "https://agamotto-osint.vercel.app")
        if origin == allowed:
            self.send_header("Access-Control-Allow-Origin", allowed)
            self.send_header("Vary", "Origin")
        self.send_header("Access-Control-Allow-Methods", "POST, OPTIONS")

    def log_message(self, fmt, *args):
        pass
