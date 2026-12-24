from http.server import BaseHTTPRequestHandler
from urllib.parse import parse_qs, urlparse, quote
import asyncio, json, os, re, time
from collections import defaultdict

try:
    import httpx
    HAS_HTTPX = True
except ImportError:
    HAS_HTTPX = False

TIMEOUT = 7.0
UNVERIFIED_STATUS_CODES = {403, 429, 503, 504, 520, 521, 522, 523, 524}
USERNAME_RE = re.compile(r'^[A-Za-z0-9._-]{1,50}$')
_HTTP_RE = re.compile(r'^https?://', re.IGNORECASE)
_RATE_CLEANUP_INTERVAL = 300.0
_last_cleanup = [0.0]


def _safe_url(url: str | None) -> str | None:
    if url and _HTTP_RE.match(url):
        return url
    return None

_rate: dict = defaultdict(list)
RATE_LIMIT = 30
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


class Platform:
    __slots__ = ("name", "cat", "url", "check", "link",
                 "method", "body", "headers", "unverified", "skip_re")

    def __init__(self, name, cat, url, check, link=None,
                 method="GET", body=None, headers=None,
                 unverified=False, skip_re=None):
        self.name = name
        self.cat = cat
        self.url = url        # None for inline-only entries
        self.check = check
        self.link = link
        self.method = method
        self.body = body
        self.headers = headers or {}
        self.unverified = unverified
        self.skip_re = skip_re  # regex: skip username (return not_found immediately)


def _se(site_name, site):
    """StackExchange — display-name match only → always unverified."""
    u_url = f"https://api.stackexchange.com/2.3/users?inname={{u}}&site={site}&pagesize=5"

    def check(r, u):
        return bool(r.get("items") and any(
            (i.get("display_name") or "").lower() == u.lower() for i in r["items"]
        ))

    def link_fn(r, u):
        return next(
            (i.get("link") for i in (r.get("items") or [])
             if (i.get("display_name") or "").lower() == u.lower()), None
        )

    return Platform(site_name, "DEV", u_url, check, link_fn, unverified=True)


def _gql_vars(query: str, variables: dict) -> bytes:
    return json.dumps({"query": query, "variables": variables}).encode()


PLATFORMS = [
    # ── CODE ───────────────────────────────────────────────────────────────
    Platform("GitHub", "CODE", "https://api.github.com/users/{u}",
             lambda r, u: bool(r.get("login")) and r.get("login", "").lower() == u.lower(),
             lambda r, u: r.get("html_url")),
    Platform("GitLab", "CODE", "https://gitlab.com/api/v4/users?username={u}",
             lambda r, u: isinstance(r, list) and any(
                 i.get("username", "").lower() == u.lower() for i in r),
             lambda r, u: next((i.get("web_url") for i in r
                                if i.get("username", "").lower() == u.lower()), None)
             if isinstance(r, list) else None),
    Platform("Bitbucket", "CODE", "https://api.bitbucket.org/2.0/users/{u}",
             lambda r, u: bool(r.get("account_id") and not r.get("error")),
             lambda r, u: (r.get("links") or {}).get("html", {}).get("href")),
    Platform("Gitea.com", "CODE", "https://gitea.com/api/v1/users/{u}",
             lambda r, u: bool(r.get("login")) and r.get("login", "").lower() == u.lower(),
             lambda r, u: r.get("html_url")),
    Platform("Codeberg", "CODE", "https://codeberg.org/api/v1/users/{u}",
             lambda r, u: bool(r.get("login")) and r.get("login", "").lower() == u.lower(),
             lambda r, u: r.get("html_url")),
    Platform("HackerNews", "CODE",
             "https://hacker-news.firebaseio.com/v0/user/{u}.json",
             lambda r, u: bool(r and r.get("id")) and r.get("id", "").lower() == u.lower(),
             lambda r, u: f"https://news.ycombinator.com/user?id={r['id']}" if r and r.get("id") else None),
    Platform("Dev.to", "CODE", "https://dev.to/api/users/by_username?url={u}",
             lambda r, u: bool(r.get("username")) and r.get("username", "").lower() == u.lower(),
             lambda r, u: f"https://dev.to/{r['username']}" if r.get("username") else None),
    Platform("DockerHub", "CODE", "https://hub.docker.com/v2/users/{u}/",
             lambda r, u: bool(r.get("username")) and r.get("username", "").lower() == u.lower(),
             lambda r, u: f"https://hub.docker.com/u/{r['username']}" if r.get("username") else None),
    Platform("Codewars", "CODE", "https://www.codewars.com/api/v1/users/{u}",
             lambda r, u: bool(r.get("username")) and r.get("username", "").lower() == u.lower(),
             lambda r, u: f"https://www.codewars.com/users/{r['username']}" if r.get("username") else None),
    Platform("Codeforces", "CODE",
             "https://codeforces.com/api/user.info?handles={u}",
             lambda r, u: r.get("status") == "OK" and bool(
                 r.get("result") and
                 r["result"][0].get("handle", "").lower() == u.lower()
             ),
             lambda r, u: f"https://codeforces.com/profile/{r['result'][0]['handle']}"
             if r.get("result") else None),
    Platform("Replit", "CODE", "https://replit.com/data/profiles/{u}",
             lambda r, u: bool(r.get("username")) and r.get("username", "").lower() == u.lower(),
             lambda r, u: f"https://replit.com/@{r['username']}" if r.get("username") else None),
    Platform("SourceHut", "CODE", "https://meta.sr.ht/api/user/{u}",
             lambda r, u: bool(r.get("name")),
             lambda r, u: f"https://sr.ht/~{r['name']}" if r.get("name") else None),
    Platform("NPM", "CODE",
             "https://registry.npmjs.org/-/user/org.couchdb.user:{u}",
             lambda r, u: bool(r.get("name")) and r.get("name", "").lower() == u.lower(),
             lambda r, u: f"https://www.npmjs.com/~{r['name']}" if r.get("name") else None),
    Platform("RubyGems", "CODE", "https://rubygems.org/api/v1/profiles/{u}.json",
             lambda r, u: bool(r.get("handle")) and r.get("handle", "").lower() == u.lower(),
             lambda r, u: f"https://rubygems.org/profiles/{r['handle']}" if r.get("handle") else None),
    Platform("Hex.pm", "CODE", "https://hex.pm/api/users/{u}",
             lambda r, u: bool(r.get("username")) and r.get("username", "").lower() == u.lower(),
             lambda r, u: f"https://hex.pm/users/{r['username']}" if r.get("username") else None),
    Platform("HuggingFace", "CODE", "https://huggingface.co/api/users/{u}",
             lambda r, u: bool(r.get("name")) and r.get("name", "").lower() == u.lower(),
             lambda r, u: f"https://huggingface.co/{u}"),
    Platform("Scratch", "CODE", "https://api.scratch.mit.edu/users/{u}/",
             lambda r, u: bool(r.get("username")) and r.get("username", "").lower() == u.lower(),
             lambda r, u: f"https://scratch.mit.edu/users/{r['username']}" if r.get("username") else None),
    Platform("Lobsters", "CODE", "https://lobste.rs/u/{u}.json",
             lambda r, u: bool(r.get("username")) and r.get("username", "").lower() == u.lower(),
             lambda r, u: f"https://lobste.rs/u/{r['username']}" if r.get("username") else None),
    # Hashnode: GraphQL variables to prevent injection
    Platform("Hashnode", "CODE", "https://gql.hashnode.com/",
             lambda r, u: bool((r.get("data") or {}).get("user", {}).get("username")),
             lambda r, u: f"https://hashnode.com/@{r['data']['user']['username']}"
             if (r.get("data") or {}).get("user") else None,
             method="POST",
             body=lambda u: _gql_vars(
                 "query ($username: String!) { user(username: $username) { username } }",
                 {"username": u}
             ),
             headers={"Content-Type": "application/json"}),
    Platform("WordPress.com", "BLOGGING",
             "https://public-api.wordpress.com/rest/v1.1/users/{u}/",
             lambda r, u: bool(r.get("ID") and r.get("login")) and
                          r.get("login", "").lower() == u.lower(),
             lambda r, u: r.get("profile_URL")),
    # ── SOCIAL ─────────────────────────────────────────────────────────────
    Platform("Reddit", "SOCIAL", "https://www.reddit.com/user/{u}/about.json",
             lambda r, u: bool((r.get("data") or {}).get("name")) and
                          (r["data"]["name"].lower() == u.lower()),
             lambda r, u: f"https://reddit.com/u/{r['data']['name']}"
             if (r.get("data") or {}).get("name") else None,
             headers={"Accept": "application/json"}),
    Platform("Keybase", "SOCIAL",
             "https://keybase.io/_/api/1.0/user/lookup.json?username={u}",
             lambda r, u: _keybase_found(r, u),
             lambda r, u: _keybase_url(r)),
    Platform("Gravatar", "SOCIAL", "https://en.gravatar.com/{u}.json",
             lambda r, u: bool(r.get("entry") and len(r["entry"]) > 0),
             lambda r, u: (r["entry"][0].get("profileUrl")) if r.get("entry") else None),
    Platform("Imgur", "SOCIAL", "https://api.imgur.com/3/account/{u}",
             lambda r, u: bool((r.get("data") or {}).get("url")) and
                          (r["data"].get("url", "").lower() == u.lower()),
             lambda r, u: f"https://imgur.com/user/{r['data']['url']}"
             if (r.get("data") or {}).get("url") else None,
             headers={"Authorization": "Client-ID 546c25a59c58ad7"}),
    # Bluesky: handles can't contain "_"
    Platform("Bluesky", "SOCIAL",
             "https://bsky.social/xrpc/com.atproto.identity.resolveHandle?handle={u}.bsky.social",
             lambda r, u: bool(r.get("did")),
             lambda r, u: f"https://bsky.app/profile/{u}.bsky.social" if r.get("did") else None,
             skip_re=re.compile(r'_')),
    Platform("Mastodon", "SOCIAL",
             "https://mastodon.social/api/v1/accounts/lookup?acct={u}",
             lambda r, u: bool(r.get("id") and r.get("username")) and
                          r.get("username", "").lower() == u.lower(),
             lambda r, u: r.get("url")),
    Platform("Lemmy", "SOCIAL",
             "https://lemmy.world/api/v3/user?username={u}&limit=1",
             lambda r, u: bool((r.get("person_view") or {}).get("person", {}).get("name")) and
                          (r["person_view"]["person"]["name"].lower() == u.lower()),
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
             lambda r, u: bool(r.get("username")) and r.get("username", "").lower() == u.lower(),
             lambda r, u: f"https://www.discogs.com/user/{r['username']}" if r.get("username") else None),
    # ── MUSIC ───────────────────────────────────────────────────────────────
    Platform("Mixcloud", "MUSIC", "https://api.mixcloud.com/{u}/",
             lambda r, u: bool(r.get("username")) and r.get("username", "").lower() == u.lower(),
             lambda r, u: r.get("url")),
    # ── GAMING ──────────────────────────────────────────────────────────────
    Platform("Lichess", "GAMING", "https://lichess.org/api/user/{u}",
             lambda r, u: bool(r.get("id")) and r.get("id", "").lower() == u.lower(),
             lambda r, u: f"https://lichess.org/@/{r['id']}" if r.get("id") else None),
    Platform("Chess.com", "GAMING", "https://api.chess.com/pub/player/{u}",
             lambda r, u: bool(r.get("username")) and r.get("username", "").lower() == u.lower(),
             lambda r, u: r.get("url")),
    # Roblox: POST /v1/usernames/users (official search endpoint)
    Platform("Roblox", "GAMING",
             "https://users.roblox.com/v1/usernames/users",
             lambda r, u: bool(r.get("data") and any(
                 d.get("name", "").lower() == u.lower() for d in r["data"]
             )),
             lambda r, u: f"https://www.roblox.com/users/{next(d['id'] for d in r['data'] if d.get('name','').lower()==u.lower())}/profile"
             if r.get("data") and any(d.get("name","").lower()==u.lower() for d in r["data"]) else None,
             method="POST",
             body=lambda u: json.dumps({"usernames": [u], "excludeBannedUsers": True}).encode(),
             headers={"Content-Type": "application/json"}),
    Platform("Minecraft", "GAMING",
             "https://api.mojang.com/users/profiles/minecraft/{u}",
             lambda r, u: bool(r.get("id") and r.get("name")) and r.get("name", "").lower() == u.lower(),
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
    # ── STREAMING (env-keyed) ───────────────────────────────────────────────
    # Twitch: keyed, see scan_one for special handling
    # YouTube: keyed, see scan_one for special handling
    # Steam: XML-based, see scan_one for special handling
    # TikTok: oEmbed, see scan_one for special handling
    # Telegram: HTML-based, see scan_one for special handling
    # ── EDUCATION ───────────────────────────────────────────────────────────
    Platform("Duolingo", "EDUCATION",
             "https://www.duolingo.com/2017-06-30/users?username={u}",
             lambda r, u: bool(r.get("users") and any(
                 usr.get("username", "").lower() == u.lower() for usr in r["users"]
             )),
             lambda r, u: f"https://www.duolingo.com/profile/{r['users'][0]['username']}"
             if r.get("users") else None),
    # ── SECURITY ────────────────────────────────────────────────────────────
    Platform("TryHackMe", "SECURITY",
             "https://tryhackme.com/api/user/exist/{u}",
             lambda r, u: r.get("exists") is True,
             lambda r, u: f"https://tryhackme.com/p/{u}"),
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
    # AniList: GraphQL variables to prevent injection
    Platform("AniList", "ANIME", "https://graphql.anilist.co",
             lambda r, u: bool((r.get("data") or {}).get("User", {}).get("name")) and
                          (r["data"]["User"]["name"].lower() == u.lower()),
             lambda r, u: f"https://anilist.co/user/{r['data']['User']['name']}"
             if (r.get("data") or {}).get("User") else None,
             method="POST",
             body=lambda u: _gql_vars(
                 "query ($name: String) { User(name: $name) { id name } }",
                 {"name": u}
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
             lambda r, u: bool(r.get("id") and r.get("username")) and
                          r.get("username", "").lower() == u.lower(),
             lambda r, u: r.get("url")),
    Platform("Infosec.exchange", "SECURITY",
             "https://infosec.exchange/api/v1/accounts/lookup?acct={u}",
             lambda r, u: bool(r.get("id") and r.get("username")) and
                          r.get("username", "").lower() == u.lower(),
             lambda r, u: r.get("url")),
    Platform("Hachyderm", "SOCIAL",
             "https://hachyderm.io/api/v1/accounts/lookup?acct={u}",
             lambda r, u: bool(r.get("id") and r.get("username")) and
                          r.get("username", "").lower() == u.lower(),
             lambda r, u: r.get("url")),
    # ── OPEN SOURCE / FUNDING ───────────────────────────────────────────────
    Platform("Open Collective", "CODE", "https://opencollective.com/{u}/json",
             lambda r, u: bool((r.get("slug") or r.get("name"))),
             lambda r, u: f"https://opencollective.com/{u}"),
    # ── SOCIAL MEDIA — always unverified (login required to verify) ─────────
    Platform("Instagram", "SOCIAL", None,
             lambda r, u: False,
             lambda r, u: f"https://instagram.com/{u}",
             unverified=True),
    Platform("X (Twitter)", "SOCIAL", None,
             lambda r, u: False,
             lambda r, u: f"https://x.com/{u}",
             unverified=True),
    Platform("Facebook", "SOCIAL", None,
             lambda r, u: False,
             lambda r, u: f"https://facebook.com/{u}",
             unverified=True),
    Platform("LinkedIn", "SOCIAL", None,
             lambda r, u: False,
             lambda r, u: f"https://linkedin.com/in/{u}",
             unverified=True),
    Platform("TikTok", "SOCIAL", None,
             lambda r, u: False,
             lambda r, u: f"https://tiktok.com/@{u}",
             unverified=True),
    Platform("Snapchat", "SOCIAL", None,
             lambda r, u: False,
             lambda r, u: f"https://snapchat.com/add/{u}",
             unverified=True),
    Platform("Threads", "SOCIAL", None,
             lambda r, u: False,
             lambda r, u: f"https://threads.net/@{u}",
             unverified=True),
]


def _keybase_found(r: dict, u: str) -> bool:
    them = r.get("them")
    if not them:
        return False
    # them can be a list or a dict
    if isinstance(them, dict):
        basics = them.get("basics") or {}
        return basics.get("username", "").lower() == u.lower()
    if isinstance(them, list):
        return bool(them) and (them[0] or {}).get("basics", {}).get("username", "").lower() == u.lower()
    return False


def _keybase_url(r: dict) -> str | None:
    them = r.get("them")
    if not them:
        return None
    if isinstance(them, dict):
        uname = (them.get("basics") or {}).get("username")
    elif isinstance(them, list) and them:
        uname = ((them[0] or {}).get("basics") or {}).get("username")
    else:
        uname = None
    return f"https://keybase.io/{uname}" if uname else None


REASON_MAP = {
    403: "login required",
    401: "login required",
    429: "rate limited by site",
    503: "service unavailable",
    504: "gateway timeout",
    520: "origin error",
    521: "web server down",
    522: "connection timed out",
    523: "origin unreachable",
    524: "timeout occurred",
}


async def scan_one(client: "httpx.AsyncClient", platform: Platform, username: str) -> dict:
    result: dict = {"name": platform.name, "cat": platform.cat,
                    "url": None, "status": "unverified", "reason": None}

    # Social media tiles: no URL to call, return unverified with link immediately
    if platform.url is None:
        result["status"] = "unverified"
        result["reason"] = "login required"
        try:
            result["url"] = _safe_url(platform.link(None, username) if platform.link else None)
        except Exception:
            pass
        return result

    # Skip if username doesn't match the platform's constraints
    if platform.skip_re and platform.skip_re.search(username):
        result["status"] = "not_found"
        result["reason"] = "username format not supported on this platform"
        return result

    url = platform.url.replace("{u}", quote(username))
    try:
        if platform.method == "POST":
            body = platform.body(username) if platform.body else b"{}"
            if isinstance(body, str):
                body = body.encode()
            resp = await client.post(
                url, content=body,
                headers={**{"Content-Type": "application/json"}, **platform.headers},
                timeout=TIMEOUT,
            )
        else:
            resp = await client.get(url, headers=platform.headers, timeout=TIMEOUT)

        sc = resp.status_code

        if sc in UNVERIFIED_STATUS_CODES:
            result["status"] = "unverified"
            result["reason"] = REASON_MAP.get(sc, f"http {sc}")
            return result

        if sc == 404:
            result["status"] = "not_found"
            return result

        # Codeforces returns 400 for not-found handles with FAILED status
        if sc == 400:
            try:
                body_json = resp.json()
                comment = str(body_json.get("comment", "")).lower()
                if "not found" in comment or body_json.get("status") == "FAILED":
                    result["status"] = "not_found"
                    return result
            except Exception:
                pass
            # Bluesky 400 "Unable to resolve handle"
            try:
                body_text = resp.text.lower()
                if "unable to resolve handle" in body_text or "invalid handle" in body_text:
                    result["status"] = "not_found"
                    return result
            except Exception:
                pass
            result["status"] = "unverified"
            result["reason"] = f"http {sc}"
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
                    result["url"] = _safe_url(platform.link(data, username) if platform.link else None)
                except Exception:
                    result["url"] = None
            else:
                result["status"] = "not_found"
        else:
            result["status"] = "unverified"
            result["reason"] = f"http {sc}"

    except Exception as exc:
        result["status"] = "unverified"
        exc_str = str(exc).lower()
        if "timeout" in exc_str:
            result["reason"] = "timeout"
        elif "connect" in exc_str:
            result["reason"] = "connection error"
        else:
            result["reason"] = "network error"

    return result


async def scan_special(client: "httpx.AsyncClient", username: str) -> list:
    """Handle platforms that need non-JSON parsing (Steam, Telegram, TikTok, YouTube, Twitch, Instagram)."""
    results = []

    # ── TikTok via oEmbed ───────────────────────────────────────────────────
    tiktok_url = f"https://www.tiktok.com/oembed?url=https://www.tiktok.com/%40{quote(username)}"
    try:
        r = await client.get(tiktok_url, timeout=TIMEOUT)
        if r.status_code == 200:
            d = r.json()
            if d.get("embed_product_id") or d.get("author_name"):
                results.append({"name": "TikTok", "cat": "SOCIAL",
                                 "url": f"https://tiktok.com/@{username}",
                                 "status": "found", "reason": None})
            else:
                results.append({"name": "TikTok", "cat": "SOCIAL", "url": None,
                                 "status": "not_found", "reason": None})
        elif r.status_code == 404:
            results.append({"name": "TikTok", "cat": "SOCIAL", "url": None,
                             "status": "not_found", "reason": None})
        else:
            results.append({"name": "TikTok", "cat": "SOCIAL", "url": None,
                             "status": "unverified", "reason": f"http {r.status_code}"})
    except Exception:
        results.append({"name": "TikTok", "cat": "SOCIAL", "url": None,
                         "status": "unverified", "reason": "timeout"})

    # ── Steam via XML ───────────────────────────────────────────────────────
    steam_url = f"https://steamcommunity.com/id/{quote(username)}?xml=1"
    try:
        r = await client.get(steam_url, timeout=TIMEOUT,
                              headers={"Accept": "application/xml, text/xml, */*"})
        if r.status_code == 200:
            text = r.text
            if "<steamID64>" in text and "<error>" not in text[:200]:
                results.append({"name": "Steam", "cat": "GAMING",
                                 "url": f"https://steamcommunity.com/id/{username}",
                                 "status": "found", "reason": None})
            else:
                results.append({"name": "Steam", "cat": "GAMING", "url": None,
                                 "status": "not_found", "reason": None})
        elif r.status_code == 404:
            results.append({"name": "Steam", "cat": "GAMING", "url": None,
                             "status": "not_found", "reason": None})
        else:
            results.append({"name": "Steam", "cat": "GAMING", "url": None,
                             "status": "unverified", "reason": f"http {r.status_code}"})
    except Exception:
        results.append({"name": "Steam", "cat": "GAMING", "url": None,
                         "status": "unverified", "reason": "timeout"})

    # ── Telegram via page scrape ────────────────────────────────────────────
    tg_url = f"https://t.me/{quote(username)}"
    try:
        r = await client.get(tg_url, timeout=TIMEOUT,
                              headers={"Accept-Language": "en-US", "User-Agent": "curl/7.88"})
        if r.status_code == 200:
            text = r.text
            # Real profiles have og:title with a real name, not the generic "Contact @username"
            import re as _re
            m = _re.search(r'<meta property="og:title" content="([^"]+)"', text)
            title = m.group(1).strip() if m else ""
            generic = f"contact @{username}".lower()
            if title and title.lower() != generic and "telegram" not in title.lower():
                results.append({"name": "Telegram", "cat": "SOCIAL",
                                 "url": tg_url, "status": "found", "reason": None})
            else:
                results.append({"name": "Telegram", "cat": "SOCIAL",
                                 "url": tg_url, "status": "unverified",
                                 "reason": "generic page — cannot confirm without login"})
        else:
            results.append({"name": "Telegram", "cat": "SOCIAL", "url": None,
                             "status": "not_found", "reason": None})
    except Exception:
        results.append({"name": "Telegram", "cat": "SOCIAL", "url": None,
                         "status": "unverified", "reason": "timeout"})

    # ── YouTube (optional key) ──────────────────────────────────────────────
    yt_key = os.environ.get("YOUTUBE_API_KEY", "")
    if yt_key:
        yt_url = (f"https://www.googleapis.com/youtube/v3/channels"
                  f"?part=snippet&forHandle={quote(username)}&key={yt_key}")
        try:
            r = await client.get(yt_url, timeout=TIMEOUT)
            if r.status_code == 200:
                d = r.json()
                items = d.get("items", [])
                if items:
                    cid = items[0].get("id", "")
                    results.append({"name": "YouTube", "cat": "SOCIAL",
                                     "url": f"https://youtube.com/@{username}",
                                     "status": "found", "reason": None})
                else:
                    results.append({"name": "YouTube", "cat": "SOCIAL", "url": None,
                                     "status": "not_found", "reason": None})
            else:
                results.append({"name": "YouTube", "cat": "SOCIAL", "url": None,
                                 "status": "unverified", "reason": f"http {r.status_code}"})
        except Exception:
            results.append({"name": "YouTube", "cat": "SOCIAL", "url": None,
                             "status": "unverified", "reason": "timeout"})

    # ── Twitch (optional keys) ──────────────────────────────────────────────
    tw_id = os.environ.get("TWITCH_CLIENT_ID", "")
    tw_secret = os.environ.get("TWITCH_CLIENT_SECRET", "")
    if tw_id and tw_secret:
        try:
            token_r = await client.post(
                "https://id.twitch.tv/oauth2/token",
                data={"client_id": tw_id, "client_secret": tw_secret,
                      "grant_type": "client_credentials"},
                timeout=TIMEOUT,
            )
            access_token = token_r.json().get("access_token", "")
            if access_token:
                users_r = await client.get(
                    f"https://api.twitch.tv/helix/users?login={quote(username)}",
                    headers={"Client-ID": tw_id, "Authorization": f"Bearer {access_token}"},
                    timeout=TIMEOUT,
                )
                if users_r.status_code == 200:
                    data = users_r.json().get("data", [])
                    if data and data[0].get("login", "").lower() == username.lower():
                        results.append({"name": "Twitch", "cat": "SOCIAL",
                                         "url": f"https://twitch.tv/{data[0]['login']}",
                                         "status": "found", "reason": None})
                    else:
                        results.append({"name": "Twitch", "cat": "SOCIAL", "url": None,
                                         "status": "not_found", "reason": None})
                else:
                    results.append({"name": "Twitch", "cat": "SOCIAL", "url": None,
                                     "status": "unverified", "reason": f"http {users_r.status_code}"})
        except Exception:
            results.append({"name": "Twitch", "cat": "SOCIAL", "url": None,
                             "status": "unverified", "reason": "error"})

    # ── Instagram (optional Meta Business Discovery API) ───────────────────
    ig_token = os.environ.get("IG_ACCESS_TOKEN", "")
    ig_user_id = os.environ.get("IG_USER_ID", "")
    if ig_token and ig_user_id:
        try:
            ig_r = await client.get(
                f"https://graph.facebook.com/v18.0/{ig_user_id}"
                f"?fields=business_discovery.fields(username,name,id)"
                f"&access_token={ig_token}"
                f"&business_discovery_username={quote(username)}",
                timeout=TIMEOUT,
            )
            if ig_r.status_code == 200:
                d = ig_r.json()
                found_name = (
                    (d.get("business_discovery") or {}).get("username", "")
                )
                if found_name.lower() == username.lower():
                    results.append({"name": "Instagram", "cat": "SOCIAL",
                                     "url": f"https://instagram.com/{found_name}",
                                     "status": "found", "reason": "Business/Creator account only"})
                else:
                    results.append({"name": "Instagram", "cat": "SOCIAL",
                                     "url": f"https://instagram.com/{username}",
                                     "status": "unverified",
                                     "reason": "not a Business/Creator account"})
            else:
                results.append({"name": "Instagram", "cat": "SOCIAL",
                                 "url": f"https://instagram.com/{username}",
                                 "status": "unverified", "reason": "login required"})
        except Exception:
            results.append({"name": "Instagram", "cat": "SOCIAL",
                             "url": f"https://instagram.com/{username}",
                             "status": "unverified", "reason": "error"})
    else:
        # Already handled as static unverified tile in PLATFORMS; skip to avoid duplicate
        pass

    return results


async def scan_all(username: str) -> list:
    async with httpx.AsyncClient(
        follow_redirects=True,
        headers={"User-Agent": "Mozilla/5.0 (compatible; OSINT/1.0)"},
        timeout=TIMEOUT,
    ) as client:
        # Filter out static social-media tiles (url=None) — handled via scan_special
        # Exception: keep them for instant unverified if no env key
        ig_token = os.environ.get("IG_ACCESS_TOKEN", "")
        static_social = {"Instagram", "X (Twitter)", "Facebook",
                         "LinkedIn", "TikTok", "Snapchat", "Threads"}

        scannable = []
        static_results = []
        for p in PLATFORMS:
            if p.url is None:
                # Will be returned as instant-unverified or handled in scan_special
                static_results.append(scan_one(client, p, username))
            else:
                scannable.append(scan_one(client, p, username))

        normal = list(await asyncio.gather(*scannable))
        statics = list(await asyncio.gather(*static_results))
        special = await scan_special(client, username)

        # Merge: special results override static ones for same platform name
        special_names = {r["name"] for r in special}
        statics_filtered = [r for r in statics if r["name"] not in special_names]

        return normal + statics_filtered + special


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
        uval = body.get("username") or body.get("u")
        if not isinstance(uval, str):
            self._send(400, {"error": "Invalid username"})
            return
        username = uval.lstrip("@").strip()
        if not username or username in (".", "..") or not USERNAME_RE.fullmatch(username):
            self._send(400, {"error": "Invalid username"})
            return
        if not HAS_HTTPX:
            self._send(500, {"error": "Server error"})
            return
        results = asyncio.run(scan_all(username))
        self._send(200, {"results": results})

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
