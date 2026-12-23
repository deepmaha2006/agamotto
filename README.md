# AGAMOTTO — The Eye of Agamotto

> *See beyond the ordinary*

AGAMOTTO is a high-performance open source intelligence (OSINT) platform built in Rust. Hunt usernames across 500+ platforms, investigate emails, analyze domains, reverse-search images, and more — all in one blazing-fast CLI and web interface.

## Features

- **Username Hunt** — scan 500+ platforms concurrently with sub-second results
- **Email OSINT** — breach lookup (XposedOrNot), Gravatar, provider detection
- **Domain Intel** — DNS records, WHOIS, tech stack detection, IP geolocation
- **Image Analysis** — EXIF extraction, reverse image search (TinEye, Google Lens, Yandex, SauceNAO)
- **Web UI** — real-time scanning dashboard with world map visualization
- **WebSocket API** — live progress streaming for all scan types

## Install

```bash
git clone https://github.com/deepmaha2006/AGAMOTTO
cd AGAMOTTO/nexus-rs
cargo build --release
./target/release/agamotto --help
```

## CLI Usage

```bash
# Hunt a username
agamotto username johndoe

# Investigate email
agamotto email target@example.com

# Domain lookup
agamotto domain example.com --json

# Image OSINT
agamotto image https://example.com/photo.jpg

# Start the web UI server
agamotto serve --port 8080
```

## Web UI

Start the server then open `http://localhost:8080`:

```bash
agamotto serve
```

## Tech Stack

- **Rust** (Axum, Tokio, Reqwest, Clap)
- **WebSockets** for real-time scan streaming
- **D3.js + TopoJSON** for the world map visualization
- **Anime.js** for UI animations
- **500+ platforms** in `data/sites.json`

## License

MIT
