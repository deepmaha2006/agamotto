# AGAMOTTO — The Eye of Agamotto

> *See beyond the ordinary*

AGAMOTTO is a browser-based open source intelligence (OSINT) platform. No backend, no install, no API keys required — runs entirely in your browser. Investigate usernames, emails, phone numbers, and domains with real-time results.

**Live:** [agamotto.vercel.app](https://agamotto.vercel.app)

---

## Features

### Username Hunt
- **46 verified API checks** — real found/not-found results with direct profile links
- **277 quick-search links** — one-click links to check manually on platforms that block CORS
- **329 platforms total**, all scanned in parallel via `Promise.allSettled`
- Covers: GitHub, GitLab, Reddit, Bluesky, Mastodon, HuggingFace, Scratch, Chess.com, Lichess, Roblox, Duolingo, TryHackMe, Speedrun.com, AniList, Kitsu, Wikipedia, Lemmy, Discogs, StackOverflow + 5 Stack Exchange sites, Codeberg, Lobsters, OpenCollective, Fosstodon, Infosec.exchange, Hachyderm, and 290+ more

**Quick-search link categories:** Social (Twitter/X, Instagram, TikTok, Snapchat, Facebook, Threads, LinkedIn, Pinterest, VK, Telegram…), Video (YouTube, Twitch, Kick, Rumble, Bilibili…), Gaming (Steam, Epic, itch.io, PSN Profiles, Fortnite/Overwatch/R6/Warzone trackers, Xbox…), Music (Spotify, SoundCloud, Bandcamp, Last.fm…), Art (Behance, Dribbble, DeviantArt, ArtStation, Pixiv…), Dev (CodePen, Kaggle, LeetCode, HackerRank…), Anime (MyAnimeList, AniDB, Crunchyroll, Anime-Planet…), Podcasts (Podbean, Spreaker, Podchaser…), Regional (Weibo, Naver Blog, Kakao Story, Baidu Tieba…), and more

### Email Investigation
All 329 platforms checked using the username part of the email, **plus** 5 email-specific API checks — all running in parallel:

| Check | What it does |
|---|---|
| **GitHub** | Searches users by email address |
| **Gravatar** | MD5 hash lookup for linked profile |
| **Keybase** | Finds Keybase profiles linked to the email |
| **EVA API** | Validates syntax, deliverability, disposable/webmail flags |
| **MailCheck.ai** | Checks if email is disposable, MX validity |

Also includes a **30+ link OSINT investigation card** in 5 categories:
- Breach & Reputation — HIBP, Dehashed, Intelligence X, LeakCheck, BreachDirectory, Snusbase
- Email Verification — Hunter.io, EVA API, MXToolbox, MailTester
- Search Engines — Google, Bing, DuckDuckGo, Yandex, StartPage
- People Search — Spokeo, BeenVerified, TruthFinder, Pipl, epieos, WhitePages, Intelius
- OSINT Tools — Epieos, Holehe, GHunt, h8mail, EmailHarvester

### Phone Scan
- International format, national format, country flag + name
- Carrier lookup, line type (mobile/landline/VoIP)
- Powered by **libphonenumber-js** (runs in browser)
- One-click links: TrueCaller, Sync.ME, CallerID Test, NumLookup, SpyDialer, Google

### Domain Intelligence
- **RDAP** WHOIS-style registration data (registrar, dates, nameservers)
- **DNS records** — A, MX, TXT, CNAME, NS via Google DNS-over-HTTPS
- **IP geolocation** — ASN, ISP, city, country via ip-api.com
- **TLD info** — country/generic classification
- Quick links to Shodan, VirusTotal, SecurityTrails, DNSdumpster, crt.sh, Wayback Machine

---

## Architecture

Pure static site — no server, no backend, no API keys.

```
static/
  index.html   ← entire app (HTML + CSS + JS in one file)
vercel.json    ← static deployment config
```

**How scanning works:**
- Verified platforms: `fetch()` with CORS mode + `AbortController` timeout (7 s each)
- All checks run via `Promise.allSettled` — parallel, non-blocking
- Link-only platforms: skip fetch entirely, populate a "Quick Search Links" section instantly
- Tiles animate in with Anime.js; world map background via D3.js + TopoJSON

---

## Deploy Your Own

### Vercel (recommended)

```bash
git clone https://github.com/deepmaha2006/AGAMOTTO
cd AGAMOTTO
vercel
```

### Any static host

Serve `static/index.html` — that's it. No build step, no dependencies to install.

```bash
# Local dev
npx serve static
# or
python -m http.server --directory static 8080
```

---

## Tech Stack

| Layer | Technology |
|---|---|
| Runtime | Browser (zero backend) |
| UI animations | Anime.js |
| World map | D3.js + TopoJSON |
| Phone parsing | libphonenumber-js |
| Email hashing | MD5 (inline, no library) |
| Deployment | Vercel (static) |

---

## License

MIT
