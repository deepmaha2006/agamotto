# Agamotto

See what is public. Check the source.

An open-source OSINT tool that checks public sources for a username, email, phone number or domain, and shows where every result came from.

[Live site](https://agamotto-osint.vercel.app) · [Report a bug](https://github.com/deepmaha2006/agamotto/issues/new?template=bug_report.yml) · [Security policy](SECURITY.md)

![Agamotto screenshot](docs/screenshot.png)

---

## What it does

| Scan | What you get |
|------|-------------|
| Username | Public account checks on 52+ sites, plus profile links to open and check yourself |
| Email | Public GitHub, Gravatar, Keybase and OpenPGP matches, known breaches, mail server and disposable address checks |
| Phone | Number format, country, line type and original carrier |
| Domain | DNS records, registration dates, registrar, IP location when available, online status and the same name in other extensions |

## How to read results

| Label | Meaning |
|-------|---------|
| Found | The source returned a public record for the exact input |
| Not found | The source reported no matching public record |
| Unverified | The source needs a login, blocked the check or did not answer. Open the link and check it yourself |

A matching username does not prove that two accounts belong to the same person. The carrier shown is the original one, because numbers can move between networks.

## What it does not do

- It does not log in to accounts, bypass blocks or reveal passwords.
- It does not find where someone lives or who owns a phone number.
- It does not save searches. There is no database.

---

## Quick start

**Website:** open [agamotto-osint.vercel.app](https://agamotto-osint.vercel.app). No account needed.

**Command line:** needs Rust 1.88 or newer.

```bash
git clone https://github.com/deepmaha2006/agamotto.git
cd agamotto
cargo run --release -p agamotto -- username octocat
cargo run --release -p agamotto -- domain example.com
```

The command-line tool sends requests to the live Agamotto API and prints JSON.

---

## Run it yourself

```bash
npm install -g vercel
cp .env.example .env.local
vercel dev
```

Every API key is optional. Without keys, those extra checks are skipped.

| Variable | Used for |
|----------|---------|
| `ALLOWED_ORIGIN` | The site address allowed to call the API |
| `HIBP_API_KEY` | Have I Been Pwned breach data |
| `TWILIO_ACCOUNT_SID`, `TWILIO_AUTH_TOKEN` | Current phone carrier |
| `YOUTUBE_API_KEY` | YouTube username check |
| `TWITCH_CLIENT_ID`, `TWITCH_CLIENT_SECRET` | Twitch username check |
| `IMGUR_CLIENT_ID` | Imgur username check |

---

## How it works

```
Browser ──POST JSON──> Rust API on Vercel ──JSON──> Public sources
                              |
Command line ──POST JSON──────┘
                              |
              Results with source links <──────────
```

```
api/            API endpoints, one Rust file each
crates/core/    Shared validation, rate limiting and safety checks
crates/cli/     Command-line tool
static/         Website: HTML, CSS, JavaScript, fonts and images
docs/           Screenshot
```

Built with Rust, Tokio, Reqwest, Hickory DNS, HTML, CSS and JavaScript. Hosted on Vercel.

---

## Security and privacy

- Searches are sent in the request body, not in the page address.
- Agamotto does not store or log what you search. The sources it checks do receive the search term.
- Domain checks refuse private and reserved network addresses.
- A strict Content Security Policy blocks inline and third-party scripts.

Read the [Privacy Policy](https://agamotto-osint.vercel.app/privacy). To report a vulnerability, follow [SECURITY.md](SECURITY.md) and please do not open a public issue.

---

## Responsible use

Use Agamotto to check your own exposure, for security work you are authorised to do, or for lawful research. Do not use it to stalk, harass, dox or screen people. See the [Terms of Use](https://agamotto-osint.vercel.app/terms).

---

## Contributing

Bug reports, new sources and fixes are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md). Changes are listed in [CHANGELOG.md](CHANGELOG.md).

---

## Author

Deepesh Kumar Mahawar · [GitHub](https://github.com/deepmaha2006) · [LinkedIn](https://www.linkedin.com/in/deepesh-mahawar/)

## License

[MIT](LICENSE)
