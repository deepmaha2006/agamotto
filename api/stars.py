from http.server import BaseHTTPRequestHandler
from urllib.parse import parse_qs, urlparse
import json, os, time

try:
    import httpx
    HAS_HTTPX = True
except ImportError:
    HAS_HTTPX = False

_cache: dict = {"count": None, "ts": 0}
CACHE_TTL = 300  # 5 minutes
REPO = "deepmaha2006/agamotto"


def get_star_count() -> int | None:
    now = time.monotonic()
    if _cache["count"] is not None and now - _cache["ts"] < CACHE_TTL:
        return _cache["count"]
    if not HAS_HTTPX:
        return None
    try:
        with httpx.Client(timeout=5.0) as client:
            r = client.get(
                f"https://api.github.com/repos/{REPO}",
                headers={"Accept": "application/vnd.github.v3+json",
                         "User-Agent": "OSINT/1.0"},
            )
            if r.status_code == 200:
                count = r.json().get("stargazers_count", 0)
                _cache["count"] = count
                _cache["ts"] = now
                return count
    except Exception:
        pass
    return _cache["count"]  # stale but better than None


class handler(BaseHTTPRequestHandler):
    def do_GET(self):
        count = get_star_count()
        self._send(200, {"count": count, "repo": f"https://github.com/{REPO}"})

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
        origin = self.headers.get("Origin", "")
        allowed = os.environ.get("ALLOWED_ORIGIN", "")
        if allowed and origin == allowed:
            self.send_header("Access-Control-Allow-Origin", allowed)
            self.send_header("Vary", "Origin")
        self.send_header("Access-Control-Allow-Methods", "GET, OPTIONS")

    def log_message(self, fmt, *args):
        pass
