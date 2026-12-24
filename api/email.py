from http.server import BaseHTTPRequestHandler
from urllib.parse import parse_qs, urlparse, quote
import asyncio, hashlib, json

try:
    import httpx
    HAS_HTTPX = True
except ImportError:
    HAS_HTTPX = False

TIMEOUT = 7.0


def _md5(s: str) -> str:
    return hashlib.md5(s.encode()).hexdigest()


async def _get(client, url, **kw) -> tuple[int, dict]:
    try:
        r = await client.get(url, timeout=TIMEOUT, **kw)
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
        headers={"User-Agent": "Mozilla/5.0 OSINT/1.0"},
        timeout=TIMEOUT,
    ) as client:
        tasks = await asyncio.gather(
            # 1 — Gravatar by email MD5
            _get(client, f"https://en.gravatar.com/{email_hash}.json"),
            # 2 — GitHub email search
            _get(client, f"https://api.github.com/search/users?q={quote(email)}+in:email",
                 headers={"Accept": "application/vnd.github.v3+json"}),
            # 3 — Keybase email lookup
            _get(client, f"https://keybase.io/_/api/1.0/user/lookup.json?emails={quote(email)}"),
            # 4 — OpenPGP WKD lookup (well-known key directory)
            _get(client, f"https://keys.openpgp.org/vks/v1/by-email/{quote(email)}"),
            # 5 — XposedOrNot breach check (no PII stored by us; XON is public)
            _get(client, f"https://api.xposedornot.com/v1/check-email/{quote(email)}"),
            # 6 — EVA email validation (validation info only, not an account check)
            _get(client, f"https://api.eva.pingutil.com/email?email={quote(email)}"),
            # 7 — MailCheck.ai (validation info only)
            _get(client, f"https://api.mailcheck.ai/email/{quote(email)}"),
        )

    g_code, g_data = tasks[0]
    gh_code, gh_data = tasks[1]
    kb_code, kb_data = tasks[2]
    pgp_code, pgp_data = tasks[3]
    xon_code, xon_data = tasks[4]
    eva_code, eva_data = tasks[5]
    mc_code, mc_data = tasks[6]

    # Gravatar
    if g_code == 200 and g_data.get("entry"):
        entry = g_data["entry"][0]
        confirmed.append({
            "name": "Gravatar",
            "cat": "SOCIAL",
            "url": entry.get("profileUrl") or f"https://gravatar.com/{email_hash}",
            "note": "Profile linked to this email",
        })

    # GitHub
    if gh_code == 200 and gh_data.get("items"):
        for item in gh_data["items"]:
            confirmed.append({
                "name": "GitHub",
                "cat": "CODE",
                "url": item.get("html_url"),
                "note": f"Account {item.get('login', '')} linked to this email",
            })

    # Keybase
    if kb_code == 200 and kb_data.get("them"):
        them = kb_data["them"]
        if them and them[0]:
            kb_user = them[0]
            uname = (kb_user.get("basics") or {}).get("username", "")
            confirmed.append({
                "name": "Keybase",
                "cat": "SOCIAL",
                "url": f"https://keybase.io/{uname}" if uname else None,
                "note": f"Account {uname} linked to this email" if uname else "Keybase account linked",
            })

    # OpenPGP WKD
    if pgp_code == 200:
        confirmed.append({
            "name": "OpenPGP (keys.openpgp.org)",
            "cat": "SECURITY",
            "url": f"https://keys.openpgp.org/search?q={quote(email)}",
            "note": "PGP public key registered for this email",
        })

    # XposedOrNot
    if xon_code == 200 and xon_data:
        breaches = xon_data.get("breaches", xon_data.get("BreachMetrics"))
        if breaches:
            count = len(breaches) if isinstance(breaches, list) else "some"
            confirmed.append({
                "name": "XposedOrNot (breach data)",
                "cat": "SECURITY",
                "url": f"https://xposedornot.com/xposed/{quote(email)}",
                "note": f"Found in {count} breach dataset(s) — verify at XposedOrNot",
            })

    # EVA — validation info, NOT an account confirmation
    if eva_code == 200 and (eva_data.get("status") == "success") and eva_data.get("data"):
        ev = eva_data["data"]
        validation["eva"] = {
            "valid_syntax": ev.get("valid_syntax", False),
            "deliverable": ev.get("deliverable", False),
            "disposable": ev.get("disposable", False),
            "webmail": ev.get("webmail", False),
        }

    # MailCheck — validation info, NOT an account confirmation
    if mc_code == 200 and mc_data:
        validation["mailcheck"] = {
            "disposable": mc_data.get("disposable", False),
            "mx": mc_data.get("mx", False),
            "alias": mc_data.get("alias", False),
        }

    return {
        "confirmed": confirmed,
        "validation": validation,
        "user": user,
        "domain": domain,
    }


class handler(BaseHTTPRequestHandler):
    def do_GET(self):
        parsed = urlparse(self.path)
        params = parse_qs(parsed.query)
        email = (params.get("e") or params.get("email") or [""])[0].strip().lower()
        if not email or "@" not in email:
            self._send(400, {"error": "Missing or invalid email ?e="})
            return
        if not HAS_HTTPX:
            self._send(500, {"error": "httpx not installed"})
            return
        result = asyncio.run(scan_email(email))
        self._send(200, result)

    def do_OPTIONS(self):
        self.send_response(204)
        self._cors()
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
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Methods", "GET, OPTIONS")

    def log_message(self, fmt, *args):
        pass
