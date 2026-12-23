# AGAMOTTO — The Eye of Agamotto

> *See beyond the ordinary*

[![Live Demo](https://img.shields.io/badge/Live%20Demo-agamotto.vercel.app-brightgreen?style=for-the-badge&logo=vercel)](https://agamotto.vercel.app)
[![GitHub](https://img.shields.io/badge/GitHub-deepmaha2006%2FAGAMOTTO-black?style=for-the-badge&logo=github)](https://github.com/deepmaha2006/AGAMOTTO)
[![Rust](https://img.shields.io/badge/CLI-Rust-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)](LICENSE)

**AGAMOTTO** is a browser-based open source intelligence (OSINT) platform. No backend, no install, no API keys required — runs entirely in your browser. Investigate usernames, emails, phone numbers, and domains with real-time results.

## 🌐 Live Tool

**→ [agamotto.vercel.app](https://agamotto.vercel.app)**

Open in any browser. No login. No install. Free.

---

## Features

### Username Hunt
- **52 verified API checks** — real found/not-found results with direct profile links
- **340 quick-search links** — one-click links for platforms that block CORS
- **392 platforms total**, all scanned in parallel via `Promise.allSettled`
- Covers: GitHub, GitLab, Reddit, Bluesky, Mastodon, HuggingFace, Scratch, Chess.com, Lichess, Roblox, Duolingo, TryHackMe, AniList, Kitsu, Wikipedia, Lemmy, Discogs, StackOverflow + SE sites, Codeberg, Lobsters, Fosstodon, Infosec.exchange, Open Collective, npm, Hashnode, Replit, AtCoder, Exercism, Unsplash, Flickr, 500px, and 360+ more

### Email Investigation
All 392 platforms checked on the email's username part, **plus** 5 email-specific API checks in parallel:

| Check | What it does |
|---|---|
| **GitHub** | Searches users by email address |
| **Gravatar** | MD5 hash lookup for linked profile |
| **Keybase** | Finds profiles linked to the email |
| **EVA API** | Validates deliverability, disposable/webmail flags |
| **MailCheck.ai** | Checks if email is disposable, MX validity |

30+ OSINT investigation links in 5 categories: Breach & Reputation, Email Verification, Search Engines, People Search, OSINT Tools.

### Phone Scan
- International format, national format, country flag + name
- Carrier lookup, line type (mobile/landline/VoIP)
- Powered by **libphonenumber-js** (runs in browser)

### Domain Intelligence
- **RDAP** WHOIS-style registration data
- **DNS records** — A, MX, TXT, CNAME, NS via Google DNS-over-HTTPS
- **IP geolocation** — ASN, ISP, city, country
- TLD availability check across 10 extensions

---

## Rust CLI

The Rust CLI runs all the same scans from your terminal and ships a self-contained web server.

### Install from source

```bash
git clone https://github.com/deepmaha2006/AGAMOTTO
cd AGAMOTTO/agamotto-rs
cargo build --release
```

The binary is at `target/release/agamotto`.

### CLI usage

```bash
# Hunt a username across 453 platforms
agamotto username johndoe

# Investigate an email address
agamotto email target@example.com

# Domain lookup
agamotto domain example.com --json

# Start the web UI server (serves embedded UI — no files needed)
agamotto serve --port 8080
```

Then open `http://localhost:8080` to use the full web interface locally.

### CLI flags

```
username  <name>  [--categories social,code] [--timeout 10] [--concurrent 50] [--json] [--csv]
email     <addr>  [--timeout 10]
domain    <host>  [--timeout 10] [--json]
serve             [--port 8080] [--host 0.0.0.0]
```

---

## Architecture

```
AGAMOTTO/
├── static/
│   └── index.html        ← entire web app (HTML + CSS + JS, single file)
├── agamotto-rs/
│   ├── src/
│   │   ├── main.rs       ← CLI entry point
│   │   ├── scanner.rs    ← async HTTP scanner (tokio + reqwest)
│   │   ├── modules/      ← username / email / domain / phone / image
│   │   └── api/          ← Axum web server (embeds index.html at compile time)
│   └── Cargo.toml
├── data/
│   └── sites.json        ← 453 platforms used by the Rust CLI
└── vercel.json           ← static deployment config + security headers
```

**Web app:** Pure static site — no server, no backend, no API keys.
All scanning runs in the browser via `fetch()` + `Promise.allSettled`.

**Rust CLI:** Self-contained binary. The web UI is embedded at compile time
(`include_str!`), so `agamotto serve` works from any directory.

**They are independent.** The website never connects to the CLI backend.
The CLI never reads from the website. Same platform data, separate runtimes.

---

## Security

All HTTP responses include:
- `Content-Security-Policy` — restricts script/style/connect sources
- `Strict-Transport-Security` — HSTS preload, 2-year max-age
- `X-Frame-Options: DENY` — prevents clickjacking
- `X-Content-Type-Options: nosniff`
- `Referrer-Policy: strict-origin-when-cross-origin`
- `Permissions-Policy: deny camera/mic/geo/payment`

---

## Deploy Your Own

### Vercel (one click)

[![Deploy with Vercel](https://vercel.com/button)](https://vercel.com/new/clone?repository-url=https://github.com/deepmaha2006/AGAMOTTO)

### Any static host

```bash
# No build step needed
npx serve static
# or
python -m http.server --directory static 8080
```

---

## Tech Stack

| Layer | Technology |
|---|---|
| Web runtime | Browser (zero backend) |
| CLI + server | Rust (Axum, Tokio, Reqwest) |
| UI animations | Anime.js |
| World map | D3.js + TopoJSON |
| Phone parsing | libphonenumber-js |
| Platform data | 453 entries in `data/sites.json` |
| Deployment | Vercel + GitHub Pages |

---

## License

MIT © [deepmaha2006](https://github.com/deepmaha2006)
