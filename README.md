<div align="center">

<img src="https://img.shields.io/badge/AGAMOTTO-v1.0.0-a0f532?style=for-the-badge&labelColor=0d1117" alt="AGAMOTTO v1.0.0"/>

# AGAMOTTO

### Open-Source OSINT Intelligence Platform

*See beyond the ordinary*

[![Live Demo](https://img.shields.io/badge/🌐%20Live-agamotto--osint.vercel.app-00d9a5?style=for-the-badge)](https://agamotto-osint.vercel.app)
[![GitHub Stars](https://img.shields.io/github/stars/deepmaha2006/agamotto?style=for-the-badge&logo=github&color=yellow)](https://github.com/deepmaha2006/agamotto/stargazers)
[![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)](LICENSE)
[![Rust](https://img.shields.io/badge/Backend-Rust-orange?style=for-the-badge&logo=rust)](Cargo.toml)
[![Deploy](https://img.shields.io/badge/Deploy-Vercel-black?style=for-the-badge&logo=vercel)](https://vercel.com/new/clone?repository-url=https://github.com/deepmaha2006/agamotto)

<br/>

> No install required. Open in a browser and start investigating.

</div>

---

## What is AGAMOTTO?

AGAMOTTO is an **open-source OSINT (Open Source Intelligence) platform** for digital investigations. Designed for security researchers, ethical hackers, journalists, and anyone who needs to gather publicly available intelligence on usernames, email addresses, phone numbers, and domains.

The frontend communicates with a **Rust serverless backend** (Vercel Functions) which queries public data sources on your behalf. The web app and the companion Rust CLI are completely independent tools.

<div align="center">

| Scan Type | Sources | Method |
|-----------|---------|--------|
| **Username Hunt** | 50+ platforms | Verified API checks with real found/not-found |
| **Email Investigation** | Gravatar, GitHub, Keybase, PGP, HIBP, MX | Parallel checks |
| **Phone Lookup** | International | phonenumbers-rs (offline) + optional Twilio live lookup |
| **Domain Intelligence** | DNS, RDAP, IP, TLD | 5 parallel checks via Rust backend |

</div>

---

## Features

### Username Hunt — 50+ Platforms

Scan platforms simultaneously with verified API results.

| Category | Platforms |
|----------|-----------|
| **Code** | GitHub, GitLab, Bitbucket, Codeberg, Gitea, HackerNews, Dev.to, DockerHub, Codewars, Codeforces, Replit, SourceHut, NPM, RubyGems, Hex.pm, HuggingFace, Scratch, Lobsters, Hashnode, WordPress.com, Open Collective |
| **Social** | Reddit, Keybase, Gravatar, Imgur, Bluesky, Mastodon, Fosstodon, Infosec.exchange, Hachyderm, Lemmy |
| **Gaming** | Lichess, Chess.com, Roblox, Minecraft, Speedrun.com, TryHackMe, Steam |
| **Music** | Discogs, Mixcloud |
| **Education** | Duolingo, Wikipedia |
| **Anime** | AniList, Kitsu |
| **Dev Communities** | StackOverflow, AskUbuntu, SuperUser, ServerFault, MathSE, PhysicsSE, Unix/Linux SE |
| **Social (login-required, unverified links)** | Instagram, X/Twitter, Facebook, LinkedIn, TikTok, Snapchat, Threads |

Special scrapers: TikTok (oEmbed), Steam (XML), Telegram, YouTube (optional key), Twitch (optional keys)

---

### Email Investigation

Checks run in parallel:

| Check | Source |
|-------|--------|
| **Gravatar** | Profile linked to email hash |
| **GitHub** | Accounts with this email in public profile or commits |
| **Keybase** | Linked identity |
| **OpenPGP** | Public PGP key at keys.openpgp.org |
| **XposedOrNot** | Breach dataset check |
| **HIBP** | HaveIBeenPwned breach check (requires API key) |
| **MX validation** | Live DNS check: does the domain accept mail? |
| **mailcheck.ai** | Disposable / alias detection |

---

### Phone Lookup

- Parses and validates with **phonenumbers-rs** (libphonenumber port) — works offline
- Shows E.164, international, and national formats
- Line type, carrier (original network), country, dial code, geocode location
- Optional **Twilio Lookups v2** for live carrier and porting data

---

### Domain Intelligence

Five checks run in parallel:

| Check | What it returns |
|-------|----------------|
| **DNS** | A, AAAA, MX, NS, TXT, SOA, CNAME records |
| **RDAP** | Registration data via rdap.org |
| **IP Info** | ASN, country, city, org via ipapi.co |
| **Reachability** | TCP probe on ports 443/80 |
| **TLD availability** | Checks 10 common TLDs for the same base name |

---

## Rust CLI

```bash
cargo build --release
./target/release/agamotto --help

# Examples
./target/release/agamotto username torvalds
./target/release/agamotto email user@example.com
./target/release/agamotto phone +14155552671
./target/release/agamotto domain github.com
```

The CLI posts to `https://agamotto-osint.vercel.app` — the same backend the web app uses.

---

## Self-Hosting

### Prerequisites

- [Rust](https://rustup.rs) 1.75+
- [Vercel CLI](https://vercel.com/docs/cli) (`npm i -g vercel`)

### Local development

```bash
git clone https://github.com/deepmaha2006/agamotto
cd agamotto

# Check the workspace builds
cargo check

# Serve the frontend locally
npx serve static -l 5500

# Optional: set your allowed origin for CORS
export ALLOWED_ORIGIN=http://localhost:5500
```

### Deploy to Vercel

```bash
vercel deploy
```

Environment variables (all optional except `ALLOWED_ORIGIN` in development):

| Variable | Purpose |
|----------|---------|
| `ALLOWED_ORIGIN` | Frontend origin (auto-set in production) |
| `TWILIO_ACCOUNT_SID` + `TWILIO_AUTH_TOKEN` | Live phone carrier lookup |
| `HIBP_API_KEY` | HaveIBeenPwned breach data |
| `YOUTUBE_API_KEY` | YouTube username search |
| `TWITCH_CLIENT_ID` + `TWITCH_CLIENT_SECRET` | Twitch username search |

See `.env.example` for the full list.

---

## Security

- Searched data (emails, phone numbers, usernames) is **never logged or stored**
- API keys are read from environment variables — never hardcoded
- POST bodies only — searched data never appears in URLs
- Rate limiting: 20–30 requests/min per IP
- CORS restricted to the production origin
- No database or external state

See [SECURITY.md](SECURITY.md) to report a vulnerability.

---

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

[MIT](LICENSE) © deepmaha2006
