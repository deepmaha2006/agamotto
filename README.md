<div align="center">

<img src="https://img.shields.io/badge/AGAMOTTO-v3.0-a0f532?style=for-the-badge&labelColor=0d1117" alt="AGAMOTTO v3.0"/>

# AGAMOTTO

### Open-Source OSINT Intelligence Platform

*See beyond the ordinary*

[![Live Demo](https://img.shields.io/badge/🌐%20Live-agamotto--osint.vercel.app-00d9a5?style=for-the-badge)](https://agamotto-osint.vercel.app)
[![GitHub Stars](https://img.shields.io/github/stars/deepmaha2006/agamotto?style=for-the-badge&logo=github&color=yellow)](https://github.com/deepmaha2006/agamotto/stargazers)
[![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)](LICENSE)
[![Tests](https://img.shields.io/badge/Tests-28%20passing-brightgreen?style=for-the-badge&logo=pytest)](tests/test_domain.py)
[![Deploy](https://img.shields.io/badge/Deploy-Vercel-black?style=for-the-badge&logo=vercel)](https://vercel.com/new/clone?repository-url=https://github.com/deepmaha2006/agamotto)

<br/>

> No install required. Open in a browser and start investigating.

</div>

---

## What is AGAMOTTO?

AGAMOTTO is an **open-source OSINT (Open Source Intelligence) platform** for digital investigations. Designed for security researchers, ethical hackers, journalists, and anyone who needs to gather publicly available intelligence on usernames, email addresses, phone numbers, and domains.

The frontend communicates with a Python serverless backend (Vercel Functions) which queries public data sources on your behalf. The web app and the companion Rust CLI are completely independent tools.

<div align="center">

| Scan Type | Sources | Method |
|-----------|---------|--------|
| **Username Hunt** | 392+ platforms | Direct API checks + quick-search links |
| **Email Investigation** | 392 platforms + 5 exclusive | Username checks + email-specific APIs |
| **Phone Lookup** | International | libphonenumber-js (offline) + optional live lookup |
| **Domain Intelligence** | DNS, RDAP, IP, TLD | 5 parallel checks via Python backend |

</div>

---

## Features

### Username Hunt — 392+ Platforms

Scan hundreds of platforms simultaneously.

**Verified API Checks** — real found/not-found results with direct profile links:

<details>
<summary>Show verified platforms</summary>

| Category | Platforms |
|----------|-----------|
| **Code** | GitHub, GitLab, Codeberg, Replit, Hashnode, npm, Exercism, AtCoder |
| **Social** | Reddit, Bluesky, Mastodon, Fosstodon, Infosec.exchange, Lemmy |
| **Gaming** | Chess.com, Lichess, Roblox, Steam (via SteamDB), TryHackMe |
| **Education** | Duolingo, Wikipedia, Scratch |
| **Anime/Manga** | AniList, Kitsu |
| **Music** | Discogs, Last.fm |
| **Dev Communities** | StackOverflow, AskUbuntu, SuperUser, ServerFault, and more |
| **Art** | Unsplash, Flickr, 500px |
| **Finance** | Open Collective |
| **Other** | HuggingFace, Lobsters |

</details>

**Quick-Search Links** — one-click links for platforms that block CORS (Instagram, Twitter/X, TikTok, Facebook, YouTube, LinkedIn, Snapchat, etc.)

---

### Email Investigation

Five email-specific API checks run in parallel alongside all username platform checks:

| Check | What it does |
|-------|-------------|
| **GitHub Email** | Finds developer accounts linked to the email |
| **Gravatar** | MD5 hash lookup for linked profile and avatar |
| **Keybase** | Finds profiles with cryptographic identity links |
| **XposedOrNot** | Breach exposure check |
| **MailCheck.ai** | Disposable provider and MX validity |

Plus 30+ investigation links organised by category (breach databases, search engines, people-search, OSINT frameworks).

---

### Phone Number Lookup

- International E.164 format with country flag
- National format per country standards
- Carrier and line type detection (Mobile / Landline / VoIP)
- Powered by **libphonenumber-js** — offline, no data leaves the browser

---

### Domain Intelligence

Five data sources queried simultaneously via the Python backend:

| Check | Data |
|-------|------|
| **DNS records** | A, AAAA, MX, NS, TXT, SOA, CNAME via Google Public DNS |
| **RDAP** | Registrar, registrant, creation date, expiry, nameservers |
| **IP info** | ASN, ISP, organisation, country, city via ipapi.co |
| **Reachability** | Whether the domain resolves and responds |
| **TLD availability** | 10 extensions (.com .net .org .io .co .dev .app .ai .me .xyz) |

SSRF protection: all resolved IPs (A and AAAA) are checked against private/loopback/link-local ranges before any outbound request.

---

## Security

Production-grade security headers on every response:

```
Content-Security-Policy      default-src 'none'; script-src 'self';
                             style-src 'self' 'unsafe-inline';
                             font-src 'self' data:; img-src 'self' data:;
                             connect-src 'self'; frame-ancestors 'none'
Strict-Transport-Security    max-age=63072000; includeSubDomains; preload
X-Frame-Options              DENY
X-Content-Type-Options       nosniff
Referrer-Policy              strict-origin-when-cross-origin
Permissions-Policy           camera=(), microphone=(), geolocation=(), payment=()
```

- **No CDN dependencies** — all scripts, fonts, and libraries self-hosted
- **No inline scripts** — `script-src 'self'` only; all JS in separate `.js` files
- **SSRF protection** — domain API resolves and validates all IPs before scanning
- **Rate limiting** — per-IP in-memory rate limiting on all API endpoints
- **Input validation** — strict pattern and length checks before any network call
- Searches are **not logged or stored** — no database, no search history

---

## Rust CLI

The companion Rust CLI runs all the same scans from your terminal with concurrent async scanning, JSON/CSV export, and a self-contained embedded web server.

### Install

```bash
git clone https://github.com/deepmaha2006/agamotto
cd agamotto/agamotto-rs
cargo build --release
# Binary at: target/release/agamotto
```

**Requirements:** Rust 1.75+ from [rustup.rs](https://rustup.rs)

### Usage

```bash
# Hunt a username
agamotto username johndoe

# Export to JSON
agamotto username johndoe --json > results.json

# Investigate an email
agamotto email target@example.com

# Domain lookup
agamotto domain example.com

# Start the web UI locally
agamotto serve --port 8080
```

### CLI Reference

```
COMMANDS:
    username <name>     Scan platforms for a username
    email    <addr>     Investigate an email address
    domain   <host>     Domain registration + DNS + IP lookup
    phone    <number>   Phone number lookup (E.164 format)
    serve               Start the web UI on localhost

OPTIONS (username):
    --categories <list>   Filter: social,code,gaming,music,art,...
    --timeout    <secs>   Per-request timeout (default: 10)
    --concurrent <n>      Max parallel requests (default: 50)
    --json                Output as JSON
    --csv                 Output as CSV
```

---

## Architecture

```
agamotto/
├── static/
│   ├── index.html              Main web app
│   ├── main.js                 Frontend scan logic (~1800 lines)
│   ├── 404.html                Custom 404 — tic-tac-toe game with minimax AI
│   ├── 404.js                  404 game logic
│   ├── privacy.html            Privacy policy (animated 3-column design)
│   ├── terms.html              Terms of use (animated 3-column design)
│   ├── legal.css               Shared legal page styles
│   ├── legal.js                Shared legal page scripts
│   ├── fonts.css               Self-hosted @font-face declarations
│   ├── fonts/                  WOFF2 font files (no Google Fonts)
│   │   ├── delagothicone-400.woff2
│   │   ├── jetbrainsmono.woff2   (variable font, 100–800)
│   │   └── poppins-{400,500,600,700}.woff2
│   └── lib/                    Self-hosted JS libraries
│       ├── anime.min.js
│       ├── d3.min.js
│       ├── topojson.min.js
│       └── countries-110m.json
│
├── api/                        Python serverless functions (Vercel)
│   ├── domain.py               Domain scan: parallel DNS/RDAP/IP/TLD checks
│   ├── email.py                Email investigation
│   ├── phone.py                Phone number lookup
│   ├── username.py             Username platform scan
│   ├── stars.py                GitHub stars OAuth
│   └── requirements.txt        Python dependencies (dnspython, requests)
│
├── agamotto-rs/                Rust CLI — independent companion tool
│   └── src/
│       ├── main.rs
│       ├── scanner.rs
│       └── modules/
│
├── tests/
│   └── test_domain.py          28 pytest unit tests (mocked, no network)
│
├── .github/
│   └── workflows/
│       └── test.yml            CI: pytest on every push and PR
│
└── vercel.json                 Vercel config + CSP security headers
```

**Two independent runtimes:**
- **Web app** — static frontend + Python serverless backend on Vercel. The web app never connects to the Rust CLI.
- **Rust CLI** — self-contained binary with the web UI HTML embedded at compile time (`include_str!`). The CLI never connects to Vercel.

---

## Tests

```bash
# Install deps
pip install -r api/requirements.txt pytest

# Run unit tests (no network — all DNS calls are mocked)
pytest tests/test_domain.py -v
```

28 tests covering:
- Private/loopback/link-local IP blocking (SSRF protection)
- `NXDOMAIN` → `no_dns` mapping (critical bug that caused 500s, now fixed)
- Timeout and partial failures — scan never crashes on a single bad check
- Happy-path domain scan with mocked DNS, RDAP, IP, TLD results

CI runs on every push and pull request via GitHub Actions.

---

## Deploy Your Own

### One-click Vercel

[![Deploy with Vercel](https://vercel.com/button)](https://vercel.com/new/clone?repository-url=https://github.com/deepmaha2006/agamotto)

Deploys in under 30 seconds. Python functions are detected automatically.

### Local development

```bash
# Install Vercel CLI
npm i -g vercel

# Run locally (Python functions + static files)
vercel dev

# Or serve static files only (no domain scan)
python -m http.server --directory static 8080
```

---

## Tech Stack

| Component | Technology | Notes |
|-----------|-----------|-------|
| Web UI | HTML5 + CSS3 + Vanilla JS | No framework, no build step |
| Backend | Python 3.12 + dnspython | Vercel serverless functions |
| Fonts | Poppins, Dela Gothic One, JetBrains Mono | Self-hosted WOFF2, no Google Fonts |
| Animations | Anime.js 3.x | Self-hosted |
| World map | D3.js + TopoJSON | Self-hosted |
| CLI | Rust + Tokio + Reqwest + Axum | Async, embedded web server |
| Tests | pytest + unittest.mock | 28 tests, mocked DNS |
| CI | GitHub Actions | pytest on push/PR |
| Deployment | Vercel | Python + static, Hobby plan |

---

## Contributing

Contributions welcome — platform additions, bug fixes, new scan types.

**Adding a platform (web):**
```js
// Verified API check:
{ name:'PlatformName', url:'https://platform.com/{username}', cat:'SOCIAL', errorType:'status_code' }

// Quick-search link only:
_lo('PlatformName', 'SOCIAL', u => `https://platform.com/search?q=${encodeURIComponent(u)}`)
```

**Adding a platform (CLI `data/sites.json`):**
```json
{
  "PlatformName": {
    "url": "https://platform.com/{username}",
    "errorType": "status_code",
    "errorCode": 404,
    "category": "social"
  }
}
```

---

## Related Tools

| Tool | Description |
|------|-------------|
| [Sherlock](https://github.com/sherlock-project/sherlock) | Python CLI, 400+ sites |
| [Maigret](https://github.com/soxoj/maigret) | Python CLI, 3000+ sites, person profiling |
| [WhatsMyName](https://github.com/WebBreacher/WhatsMyName) | Username enumeration dataset |
| [theHarvester](https://github.com/laramies/theHarvester) | Email + subdomain harvesting |

---

## Legal & Ethics

AGAMOTTO is designed for **legal, ethical OSINT** only:
- Investigating your own accounts and exposure
- Security research with explicit authorisation
- Journalism on public figures (public information only)
- CTF and educational environments

**Do not use** for stalking, harassment, doxxing, or any activity that violates local law or platform terms of service. See the full [Terms of Use](https://agamotto-osint.vercel.app/terms) and [Privacy Policy](https://agamotto-osint.vercel.app/privacy).

---

## License

MIT License — Copyright (c) 2026 deepmaha2006

---

<div align="center">

**[Live Tool](https://agamotto-osint.vercel.app)** · **[Privacy Policy](https://agamotto-osint.vercel.app/privacy)** · **[Terms of Use](https://agamotto-osint.vercel.app/terms)** · **[Report Bug](https://github.com/deepmaha2006/agamotto/issues)**

Made with focus and patience · Star the repo if it helped you

</div>
