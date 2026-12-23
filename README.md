<div align="center">

<img src="https://img.shields.io/badge/AGAMOTTO-v2.4-blueviolet?style=for-the-badge&labelColor=0d1117" alt="AGAMOTTO"/>

# AGAMOTTO

### Open-Source OSINT Intelligence Platform

*See beyond the ordinary*

[![Live Demo](https://img.shields.io/badge/🌐%20Live%20Demo-agamotto--osint.vercel.app-00d9a5?style=for-the-badge)](https://agamotto-osint.vercel.app)
[![GitHub Stars](https://img.shields.io/github/stars/deepmaha2006/agamotto?style=for-the-badge&logo=github&color=yellow)](https://github.com/deepmaha2006/agamotto/stargazers)
[![GitHub Forks](https://img.shields.io/github/forks/deepmaha2006/agamotto?style=for-the-badge&logo=github&color=orange)](https://github.com/deepmaha2006/agamotto/network)
[![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)](LICENSE)
[![Rust](https://img.shields.io/badge/CLI-Rust-ce422b?style=for-the-badge&logo=rust)](https://www.rust-lang.org)
[![Deploy](https://img.shields.io/badge/Deploy-Vercel-black?style=for-the-badge&logo=vercel)](https://vercel.com/new/clone?repository-url=https://github.com/deepmaha2006/agamotto)

<br/>

> **No install. No API keys. No backend.**
> Open in a browser and start investigating.

</div>

---

## What is AGAMOTTO?

AGAMOTTO is a **browser-native OSINT (Open Source Intelligence) platform** for digital investigations. Designed for security researchers, ethical hackers, journalists, and anyone who needs to gather publicly available intelligence on usernames, email addresses, phone numbers, and domains.

Everything runs **entirely in your browser** using the browser's native `fetch()` API — no server, no proxy, no data leaves your machine to a middleman. The only connections made are directly from your browser to the target platforms.

<div align="center">

| Scan Type | Platforms | Method |
|-----------|-----------|--------|
| **Username Hunt** | 392 platforms | 52 live API checks + 340 quick-search links |
| **Email Investigation** | 392 + 5 exclusive | All username platforms + 5 email-specific APIs |
| **Phone Lookup** | International | libphonenumber-js (browser-native) |
| **Domain Intelligence** | RDAP, DNS, IP, TLD | 4 data sources in parallel |

</div>

---

## Features

### Username Hunt — 392 Platforms

Scan 392 platforms simultaneously using `Promise.allSettled` for maximum speed.

**52 Verified API Checks** — real found/not-found results with direct profile links:

<details>
<summary>Show all 52 verified platforms</summary>

| Category | Platforms |
|----------|-----------|
| **Code** | GitHub, GitLab, Codeberg, Replit, Hashnode, npm, Exercism, AtCoder |
| **Social** | Reddit, Bluesky, Mastodon, Fosstodon, Infosec.exchange, Lemmy |
| **Gaming** | Chess.com, Lichess, Roblox, Steam (via SteamDB), TryHackMe |
| **Education** | Duolingo, Wikipedia, Scratch |
| **Anime/Manga** | AniList, Kitsu |
| **Music** | Discogs, Last.fm |
| **Dev Communities** | StackOverflow, AskUbuntu, SuperUser, ServerFault, and 8 more SE sites |
| **Art** | Unsplash, Flickr, 500px |
| **Finance** | Open Collective |
| **Other** | HuggingFace, Lobsters |

</details>

**340 Quick-Search Links** — one-click links for platforms that block CORS (Instagram, Twitter/X, TikTok, Facebook, YouTube, LinkedIn, Snapchat, etc.)

> **Why not check all platforms directly?**
> Major social networks (Instagram, Twitter/X, TikTok, Snapchat, Facebook) actively block browser-side CORS requests. These 340 platforms generate instant search links so you can verify manually with one click — no typing required.

---

### Email Investigation

Five email-specific API checks run **in parallel** alongside all 392 username platform checks:

| Check | What it does | Why it matters |
|-------|-------------|----------------|
| **GitHub Email** | Searches GitHub users by email | Finds developer accounts |
| **Gravatar** | MD5 hash lookup for linked profile | Reveals associated accounts and avatar |
| **Keybase** | Finds profiles linked to the email | Cryptographic identity verification |
| **EVA API** | Deliverability, disposable/webmail flag | Is this a real inbox? |
| **MailCheck.ai** | Checks disposable providers, MX validity | Is this a temporary email? |

**Plus 30+ investigation links** organized in 5 categories:
- Breach & Reputation (HaveIBeenPwned, Dehashed, etc.)
- Email Verification tools
- Search Engine lookups
- People Search engines
- OSINT framework links

---

### Phone Number Lookup

- International E.164 format with country flag
- National format per country standards
- Carrier and line type (Mobile / Landline / VoIP / Unknown)
- Powered by **libphonenumber-js** — Google's phone number library, runs in browser

---

### Domain Intelligence

Four data sources queried simultaneously:

| Source | Data |
|--------|------|
| **RDAP** | Registrar, registrant, creation date, expiry, nameservers |
| **Google DNS-over-HTTPS** | A, MX, TXT, CNAME, NS records |
| **ip-api.com** | ASN, ISP, organization, country, city |
| **TLD availability** | Checks 10 extensions (.com .net .org .io .co .dev .app .ai .me .xyz) |

---

## Security

All HTTP responses include production-grade security headers:

```
Content-Security-Policy      default-src 'none'; script-src 'self' 'unsafe-inline' (CDN only)
Strict-Transport-Security    max-age=63072000; includeSubDomains; preload
X-Frame-Options              DENY
X-Content-Type-Options       nosniff
Referrer-Policy              strict-origin-when-cross-origin
Permissions-Policy           camera=(), microphone=(), geolocation=(), payment=()
```

Input validation includes XSS (`<`, `>`, `"`, `'`, `&`) and SQL injection pattern rejection before any scan starts. All API response data is HTML-escaped before rendering.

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

**Requirements:** Rust 1.75+ (install at [rustup.rs](https://rustup.rs))

### Usage

```bash
# Hunt a username across 453 platforms
agamotto username johndoe

# Export results to JSON
agamotto username johndoe --json > results.json

# Investigate an email
agamotto email target@example.com

# Domain lookup
agamotto domain example.com

# Start the web UI locally (HTML embedded in binary — no files needed)
agamotto serve --port 8080
# → Open http://localhost:8080
```

### CLI Reference

```
USAGE:
    agamotto <COMMAND>

COMMANDS:
    username <name>     Scan 453 platforms for a username
    email    <addr>     Investigate an email address
    domain   <host>     Domain registration + DNS + IP lookup
    phone    <number>   Phone number lookup (E.164 format)
    serve               Start the web UI on localhost

OPTIONS (username):
    --categories <list>   Filter: social,code,gaming,music,art,...
    --timeout    <secs>   Per-request timeout (default: 10)
    --concurrent <n>      Max parallel requests (default: 50)
    --nsfw                Include adult platforms
    --json                Output as JSON
    --csv                 Output as CSV

OPTIONS (serve):
    --port <port>         Port to listen on (default: 8080)
    --host <addr>         Bind address (default: 127.0.0.1)
```

---

## Architecture

```
agamotto/
├── static/
│   └── index.html          Single-file web app (HTML + CSS + JS, ~3,500 lines)
│
├── agamotto-rs/            Rust CLI + embedded web server
│   ├── src/
│   │   ├── main.rs         CLI entry point (clap + tokio)
│   │   ├── scanner.rs      Async HTTP scanner (reqwest + semaphore)
│   │   ├── models.rs       Shared data types
│   │   ├── modules/
│   │   │   ├── username.rs  Username scan logic
│   │   │   ├── email.rs     Email investigation
│   │   │   ├── domain.rs    Domain + DNS + RDAP
│   │   │   ├── phone.rs     Phone parsing
│   │   │   └── image.rs     Reverse image search
│   │   └── api/
│   │       ├── routes.rs    Axum web server (HTML embedded via include_str!)
│   │       └── ws.rs        WebSocket progress streaming
│   └── Cargo.toml
│
├── data/
│   └── sites.json          453-platform database (used by Rust CLI)
│
├── .github/
│   └── workflows/
│       └── pages.yml       GitHub Pages auto-deploy on push
│
└── vercel.json             Static deployment + security headers config
```

**Two runtimes, same data, completely independent:**
- **Web app** — pure static site, zero backend. All HTTP requests go from your browser directly to target platforms. Vercel only serves the HTML file.
- **Rust CLI** — self-contained binary. The web UI HTML is embedded at compile time (`include_str!`), so `agamotto serve` requires no external files.

They share the same platform intelligence but never communicate with each other.

---

## Deploy Your Own

### One-click Vercel

[![Deploy with Vercel](https://vercel.com/button)](https://vercel.com/new/clone?repository-url=https://github.com/deepmaha2006/agamotto)

No configuration needed. Static site — deploys in under 10 seconds.

### Local (any static server)

```bash
# Python
python -m http.server --directory static 8080

# Node.js
npx serve static

# Or just open static/index.html directly in your browser
```

### GitHub Pages

GitHub Pages auto-deploys on every push via the included Actions workflow. Enable it once:
`Repository Settings → Pages → Source: GitHub Actions`

---

## Tech Stack

| Component | Technology | Purpose |
|-----------|-----------|---------|
| Web UI | HTML5 + CSS3 + Vanilla JS | Single-file, zero build step |
| Scan engine (browser) | `fetch()` + `Promise.allSettled` | Parallel HTTP checks |
| Scan engine (CLI) | Rust + Tokio + Reqwest | Async concurrent scanning |
| Web server (CLI) | Axum 0.7 | Embedded HTTP server |
| Phone parsing | libphonenumber-js | Google's phone number library |
| UI animations | Anime.js 3.x | Smooth transitions |
| World map | D3.js + TopoJSON | Domain IP geolocation viz |
| Platform database | JSON (453 entries) | Shared between CLI and web |
| Deployment | Vercel + GitHub Pages | Dual static hosting |

---

## Contributing

Contributions are welcome — platform additions, bug fixes, and new scan types.

**Adding a platform:**
1. For the web UI: add an entry to the `platforms` array in `static/index.html`
2. For the CLI: add an entry to `data/sites.json`
3. Use `linkOnly: true` / `"error_type": "link_only"` for platforms that block CORS

**Platform entry format (web):**
```js
// Verified API check:
{ name:'PlatformName', url:'https://platform.com/{username}', cat:'SOCIAL', errorType:'status_code' }

// Quick-search link only:
_lo('PlatformName', 'SOCIAL', u => `https://platform.com/search?q=${encodeURIComponent(u)}`)
```

**Platform entry format (CLI `data/sites.json`):**
```json
{
  "PlatformName": {
    "url": "https://platform.com/{username}",
    "urlProbe": null,
    "errorType": "status_code",
    "errorCode": 404,
    "errorMsg": null,
    "category": "social",
    "isNSFW": false,
    "regexCheck": null,
    "tags": ["social"]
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
- Investigating your own accounts
- Security research with explicit authorization
- Journalism on public figures (public information only)
- CTF/educational environments

**Do not use** for stalking, harassment, doxxing, or any activity that violates local law or platform terms of service. The developer assumes no liability for misuse.

---

## License

```
MIT License

Copyright (c) 2024 deepmaha2006

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so.
```

---

<div align="center">

**[Live Tool](https://agamotto-osint.vercel.app)** · **[Report Bug](https://github.com/deepmaha2006/agamotto/issues)** · **[Request Platform](https://github.com/deepmaha2006/agamotto/issues)**

Made with focus and patience · Star the repo if it helped you

</div>
