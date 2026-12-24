from http.server import BaseHTTPRequestHandler
from urllib.parse import parse_qs, urlparse, quote
import asyncio, json

try:
    import httpx
    HAS_HTTPX = True
except ImportError:
    HAS_HTTPX = False

TIMEOUT = 7.0
UNVERIFIED_STATUS_CODES = {403, 429, 503, 504, 520, 521, 522, 523, 524}


class Platform:
    __slots__ = ("name", "cat", "url", "check", "link",
                 "method", "body", "headers", "unverified")

    def __init__(self, name, cat, url, check, link=None,
                 method="GET", body=None, headers=None, unverified=False):
        self.name = name
        self.cat = cat
        self.url = url
        self.check = check
        self.link = link
        self.method = method
        self.body = body
        self.headers = headers or {}
        self.unverified = unverified  # True = best result is "unverified", not "found"


def _se(site_name, site):
    """StackExchange site — display-name match only → always unverified."""
    u_url = f"https://api.stackexchange.com/2.3/users?inname={{u}}&site={site}&pagesize=5"

    def check(r, u):
        return bool(r.get("items") and any(
            (i.get("display_name") or "").lower() == u.lower() for i in r["items"]
        ))

    def link(r, u):
        return next(
            (i.get("link") for i in (r.get("items") or [])
             if (i.get("display_name") or "").lower() == u.lower()), None
        )

    return Platform(site_name, "DEV", u_url, check, link, unverified=True)


PLATFORMS = [
    # ── CODE ───────────────────────────────────────────────────────────────
    Platform("GitHub", "CODE", "https://api.github.com/users/{u}",
             lambda r, u: bool(r.get("login")),
             lambda r, u: r.get("html_url")),
    Platform("GitLab", "CODE", "https://gitlab.com/api/v4/users?username={u}",
             lambda r, u: isinstance(r, list) and len(r) > 0,
             lambda r, u: r[0].get("web_url") if isinstance(r, list) and r else None),
    Platform("Bitbucket", "CODE", "https://api.bitbucket.org/2.0/users/{u}",
             lambda r, u: bool(r.get("username")),
             lambda r, u: (r.get("links") or {}).get("html", {}).get("href")),
    Platform("Gitea.com", "CODE", "https://gitea.com/api/v1/users/{u}",
             lambda r, u: bool(r.get("login")),
             lambda r, u: r.get("html_url")),
    Platform("Codeberg", "CODE", "https://codeberg.org/api/v1/users/{u}",
             lambda r, u: bool(r.get("login")),
             lambda r, u: r.get("html_url")),
    Platform("HackerNews", "CODE",
             "https://hacker-news.firebaseio.com/v0/user/{u}.json",
             lambda r, u: bool(r and r.get("id")),
             lambda r, u: f"https://news.ycombinator.com/user?id={r['id']}" if r and r.get("id") else None),
    Platform("Dev.to", "CODE", "https://dev.to/api/users/by_username?url={u}",
             lambda r, u: bool(r.get("id")),
             lambda r, u: f"https://dev.to/{r['username']}" if r.get("username") else None),
    Platform("DockerHub", "CODE", "https://hub.docker.com/v2/users/{u}/",
             lambda r, u: bool(r.get("username")),
             lambda r, u: f"https://hub.docker.com/u/{r['username']}" if r.get("username") else None),
    Platform("Codewars", "CODE", "https://www.codewars.com/api/v1/users/{u}",
             lambda r, u: bool(r.get("username")),
             lambda r, u: f"https://www.codewars.com/users/{r['username']}" if r.get("username") else None),
    Platform("Codeforces", "CODE",
             "https://codeforces.com/api/user.info?handles={u}",
             lambda r, u: r.get("status") == "OK",
             lambda r, u: f"https://codeforces.com/profile/{r['result'][0]['handle']}"
             if r.get("result") else None),
    Platform("Exercism", "CODE", "https://exercism.org/api/v2/profiles/{u}",
             lambda r, u: bool(r.get("user")),
             lambda r, u: f"https://exercism.org/profiles/{r['user']['handle']}"
             if r.get("user") else None),
    Platform("Hashnode", "CODE", "https://api.hashnode.com/",
             lambda r, u: bool((r.get("data") or {}).get("user", {}).get("username")),
             lambda r, u: f"https://{r['data']['user']['username']}.hashnode.dev"
             if (r.get("data") or {}).get("user") else None,
             method="POST",
             body=lambda u: json.dumps({"query": '{user(username:"' + u.replace('"', '') + '"){username}}'}),
             headers={"Content-Type": "application/json"}),
    Platform("Replit", "CODE", "https://replit.com/data/profiles/{u}",
             lambda r, u: bool(r.get("username")),
             lambda r, u: f"https://replit.com/@{r['username']}" if r.get("username") else None),
    Platform("SourceHut", "CODE", "https://meta.sr.ht/api/user/{u}",
             lambda r, u: bool(r.get("name")),
             lambda r, u: f"https://sr.ht/~{r['name']}" if r.get("name") else None),
    Platform("NPM", "CODE",
             "https://registry.npmjs.org/-/user/org.couchdb.user:{u}",
             lambda r, u: bool(r.get("name")),
             lambda r, u: f"https://www.npmjs.com/~{r['name']}" if r.get("name") else None),
    Platform("RubyGems", "CODE", "https://rubygems.org/api/v1/profiles/{u}.json",
             lambda r, u: bool(r.get("handle")),
             lambda r, u: f"https://rubygems.org/profiles/{r['handle']}" if r.get("handle") else None),
    Platform("Hex.pm", "CODE", "https://hex.pm/api/users/{u}",
             lambda r, u: bool(r.get("username")),
             lambda r, u: f"https://hex.pm/users/{r['username']}" if r.get("username") else None),
    Platform("HuggingFace", "CODE", "https://huggingface.co/api/users/{u}",
             lambda r, u: bool(r.get("id") or r.get("name")),
             lambda r, u: f"https://huggingface.co/{u}"),
    Platform("Scratch", "CODE", "https://api.scratch.mit.edu/users/{u}/",
             lambda r, u: bool(r.get("id") and r.get("username")),
             lambda r, u: f"https://scratch.mit.edu/users/{r['username']}" if r.get("username") else None),
    Platform("Lobsters", "CODE", "https://lobste.rs/u/{u}.json",
             lambda r, u: bool(r.get("username")),
             lambda r, u: f"https://lobste.rs/u/{r['username']}" if r.get("username") else None),
    Platform("WordPress", "BLOGGING",
             "https://public-api.wordpress.com/rest/v1.1/users/{u}/",
             lambda r, u: bool(r.get("ID")),
             lambda r, u: r.get("profile_URL")),
    # ── SOCIAL ─────────────────────────────────────────────────────────────
    Platform("Reddit", "SOCIAL", "https://www.reddit.com/user/{u}/about.json",
             lambda r, u: bool((r.get("data") or {}).get("name")),
             lambda r, u: f"https://reddit.com/u/{r['data']['name']}"
             if (r.get("data") or {}).get("name") else None),
    Platform("Keybase", "SOCIAL",
             "https://keybase.io/_/api/1.0/user/lookup.json?username={u}",
             lambda r, u: bool(r.get("them") and len(r["them"]) > 0),
             lambda r, u: f"https://keybase.io/{r['them'][0]['basics']['username']}"
             if r.get("them") else None),
    Platform("Gravatar", "SOCIAL", "https://en.gravatar.com/{u}.json",
             lambda r, u: bool(r.get("entry") and len(r["entry"]) > 0),
             lambda r, u: (r["entry"][0].get("profileUrl")) if r.get("entry") else None),
    Platform("Imgur", "SOCIAL", "https://api.imgur.com/3/account/{u}",
             lambda r, u: bool((r.get("data") or {}).get("url")),
             lambda r, u: f"https://imgur.com/user/{r['data']['url']}"
             if (r.get("data") or {}).get("url") else None,
             headers={"Authorization": "Client-ID 546c25a59c58ad7"}),
    Platform("Bluesky", "SOCIAL",
             "https://bsky.social/xrpc/com.atproto.identity.resolveHandle?handle={u}.bsky.social",
             lambda r, u: bool(r.get("did")),
             lambda r, u: f"https://bsky.app/profile/{u}.bsky.social" if r.get("did") else None),
    Platform("Mastodon", "SOCIAL",
             "https://mastodon.social/api/v1/accounts/lookup?acct={u}",
             lambda r, u: bool(r.get("id") and r.get("username")),
             lambda r, u: r.get("url")),
    Platform("Lemmy", "SOCIAL",
             "https://lemmy.world/api/v3/user?username={u}&limit=1",
             lambda r, u: bool((r.get("person_view") or {}).get("person", {}).get("name")),
             lambda r, u: ((r.get("person_view") or {}).get("person") or {}).get("actor_id")),
    Platform("Wikipedia", "KNOWLEDGE",
             "https://en.wikipedia.org/w/api.php?action=query&list=users&ususers={u}&format=json",
             lambda r, u: (
                 bool(r.get("query", {}).get("users")) and
                 bool((r["query"]["users"][0] if r["query"]["users"] else {}).get("userid")) and
                 "missing" not in (r["query"]["users"][0] if r["query"]["users"] else {}) and
                 "invalid" not in (r["query"]["users"][0] if r["query"]["users"] else {})
             ),
             lambda r, u: f"https://en.wikipedia.org/wiki/User:{u}"),
    Platform("Discogs", "MUSIC", "https://api.discogs.com/users/{u}",
             lambda r, u: bool(r.get("username")),
             lambda r, u: f"https://www.discogs.com/user/{r['username']}" if r.get("username") else None),
    # ── MUSIC ───────────────────────────────────────────────────────────────
    Platform("Mixcloud", "MUSIC", "https://api.mixcloud.com/{u}/",
             lambda r, u: bool(r.get("key")),
             lambda r, u: r.get("url")),
    # ── GAMING ──────────────────────────────────────────────────────────────
    Platform("Lichess", "GAMING", "https://lichess.org/api/user/{u}",
             lambda r, u: bool(r.get("id")),
             lambda r, u: f"https://lichess.org/@/{r['id']}" if r.get("id") else None),
    Platform("Chess.com", "GAMING", "https://api.chess.com/pub/player/{u}",
             lambda r, u: bool(r.get("url")),
             lambda r, u: r.get("url")),
    Platform("Roblox", "GAMING",
             "https://users.roblox.com/v1/users/search?keyword={u}&limit=3",
             lambda r, u: bool(
                 r.get("data") and r["data"] and
                 r["data"][0].get("name", "").lower() == u.lower()
             ),
             lambda r, u: f"https://www.roblox.com/users/{r['data'][0]['id']}/profile"
             if r.get("data") and r["data"] else None),
    Platform("Minecraft", "GAMING",
             "https://api.mojang.com/users/profiles/minecraft/{u}",
             lambda r, u: bool(r.get("id") and r.get("name")),
             lambda r, u: f"https://namemc.com/profile/{r['name']}" if r.get("name") else None),
    Platform("Speedrun.com", "GAMING",
             "https://www.speedrun.com/api/v1/users?name={u}&max=1",
             lambda r, u: bool(r.get("data") and any(
                 (d.get("names") or {}).get("international", "").lower() == u.lower()
                 for d in r["data"]
             )),
             lambda r, u: next(
                 (d.get("weblink") for d in (r.get("data") or [])
                  if (d.get("names") or {}).get("international", "").lower() == u.lower()), None
             )),
    # ── EDUCATION ───────────────────────────────────────────────────────────
    Platform("Duolingo", "EDUCATION",
             "https://www.duolingo.com/2017-06-30/users?username={u}",
             lambda r, u: bool(r.get("users") and len(r["users"]) > 0),
             lambda r, u: f"https://www.duolingo.com/profile/{r['users'][0]['username']}"
             if r.get("users") else None),
    # ── SECURITY ────────────────────────────────────────────────────────────
    Platform("TryHackMe", "SECURITY",
             "https://tryhackme.com/api/user/exist/{u}",
             lambda r, u: r.get("exists") is True or r.get("status") == "found",
             lambda r, u: None),
    # ── Q&A / DEV (StackExchange — display name only → unverified) ──────────
    Platform("StackOverflow", "DEV",
             "https://api.stackexchange.com/2.3/users?inname={u}&site=stackoverflow&pagesize=5",
             lambda r, u: bool(r.get("items") and any(
                 (i.get("display_name") or "").lower() == u.lower() for i in r["items"]
             )),
             lambda r, u: next(
                 (i.get("link") for i in (r.get("items") or [])
                  if (i.get("display_name") or "").lower() == u.lower()), None
             ),
             unverified=True),
    _se("AskUbuntu", "askubuntu"),
    _se("SuperUser", "superuser"),
    _se("ServerFault", "serverfault"),
    _se("MathSE", "math"),
    _se("PhysicsSE", "physics"),
    _se("UnicodeLinux", "unix"),
    # ── ANIME ───────────────────────────────────────────────────────────────
    Platform("AniList", "ANIME", "https://graphql.anilist.co",
             lambda r, u: bool((r.get("data") or {}).get("User", {}).get("name")),
             lambda r, u: f"https://anilist.co/user/{r['data']['User']['name']}"
             if (r.get("data") or {}).get("User") else None,
             method="POST",
             body=lambda u: json.dumps(
                 {"query": '{User(name:"' + u.replace('"', '') + '"){id name}}'}
             ),
             headers={"Content-Type": "application/json"}),
    Platform("Kitsu", "ANIME",
             "https://kitsu.app/api/edge/users?filter[name]={u}",
             lambda r, u: bool(r.get("data") and any(
                 (d.get("attributes") or {}).get("name", "").lower() == u.lower()
                 for d in r["data"]
             )),
             lambda r, u: next(
                 (f"https://kitsu.app/users/{d['attributes']['name']}"
                  for d in (r.get("data") or [])
                  if (d.get("attributes") or {}).get("name", "").lower() == u.lower()), None
             )),
    # ── MASTODON INSTANCES ──────────────────────────────────────────────────
    Platform("Fosstodon", "SOCIAL",
             "https://fosstodon.org/api/v1/accounts/lookup?acct={u}",
             lambda r, u: bool(r.get("id") and r.get("username")),
             lambda r, u: r.get("url")),
    Platform("Infosec.exchange", "SECURITY",
             "https://infosec.exchange/api/v1/accounts/lookup?acct={u}",
             lambda r, u: bool(r.get("id") and r.get("username")),
             lambda r, u: r.get("url")),
    Platform("Hachyderm", "SOCIAL",
             "https://hachyderm.io/api/v1/accounts/lookup?acct={u}",
             lambda r, u: bool(r.get("id") and r.get("username")),
             lambda r, u: r.get("url")),
    # ── OPEN SOURCE / FUNDING ───────────────────────────────────────────────
    Platform("Open Collective", "CODE", "https://opencollective.com/{u}/json",
             lambda r, u: bool(r.get("slug") or r.get("name")),
             lambda r, u: f"https://opencollective.com/{u}"),
]


async def scan_one(client: "httpx.AsyncClient", platform: Platform, username: str) -> dict:
    result: dict = {"name": platform.name, "cat": platform.cat, "url": None, "status": "unverified"}
    url = platform.url.replace("{u}", quote(username))
    try:
        if platform.method == "POST":
            resp = await client.post(
                url, content=platform.body(username),
                headers={**{"Content-Type": "application/json"}, **platform.headers},
                timeout=TIMEOUT,
            )
        else:
            resp = await client.get(url, headers=platform.headers, timeout=TIMEOUT)

        sc = resp.status_code
        if sc in UNVERIFIED_STATUS_CODES:
            result["status"] = "unverified"
            return result
        if sc == 404:
            result["status"] = "not_found"
            return result
        if 200 <= sc < 300:
            try:
                data = resp.json()
            except Exception:
                data = {}
            found = platform.check(data, username)
            if found:
                result["status"] = "unverified" if platform.unverified else "found"
                try:
                    result["url"] = platform.link(data, username) if platform.link else None
                except Exception:
                    result["url"] = None
            else:
                result["status"] = "not_found"
        else:
            result["status"] = "unverified"
    except Exception:
        result["status"] = "unverified"
    return result


async def scan_all(username: str) -> list:
    async with httpx.AsyncClient(
        follow_redirects=True,
        headers={"User-Agent": "Mozilla/5.0 (compatible; OSINT/1.0)"},
        timeout=TIMEOUT,
    ) as client:
        tasks = [scan_one(client, p, username) for p in PLATFORMS]
        return list(await asyncio.gather(*tasks))


class handler(BaseHTTPRequestHandler):
    def do_GET(self):
        parsed = urlparse(self.path)
        params = parse_qs(parsed.query)
        username = (params.get("u") or params.get("username") or [""])[0].strip()
        if not username or len(username) > 50:
            self._send(400, {"error": "Missing or invalid username ?u="})
            return
        if not HAS_HTTPX:
            self._send(500, {"error": "httpx not installed"})
            return
        results = asyncio.run(scan_all(username))
        self._send(200, {"results": results})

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
