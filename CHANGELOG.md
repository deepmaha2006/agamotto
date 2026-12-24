# Changelog

All notable changes to AGAMOTTO are documented here.

## [1.1.0] — 2026-12-24

### Added
- Domain scan returns five typed statuses: `online`, `offline`, `not_registered`, `no_dns_found`, `could_not_check`
- NXDOMAIN detection via hickory-resolver typed error (no longer string-matching)
- IP geolocation failure shown as "Location: could not check" in domain results
- `IMGUR_CLIENT_ID` optional env var — Imgur username check skipped gracefully when not set

### Changed
- Removed hardcoded Imgur Client-ID from backend and frontend
- Removed people-search links (Spokeo, BeenVerified, TruthFinder, Pipl, WhitePages, Intelius, Snusbase) from email and phone results
- Email sources each have a 3-second timeout; slow sources show as "could not check" and do not block others
- Domain 400 response shows "Enter a domain name, such as example.com" (no retry button)
- Visit button and DNS section hidden for domains that do not exist
- Domain scan `updateCounts` now reflects real data return counts
- CI workflow: push trigger limited to `main` branch only
- Renamed "UnicodeLinux" to "Unix & Linux" in username scan
- Removed dead `url`, `check`, `headers`, `method`, `bodyFn` fields from PLATFORMS array in frontend

### Removed
- Removed an unused third-party integration

## [1.0.0] — 2026-12-24

### Added
- Rust serverless backend: replaced all Python API handlers with Rust (vercel_runtime 2.4, hickory-resolver 0.26, phonenumbers-rs 0.1)
- Shared `crates/core` library: CORS, per-IP rate limiting, input validation
- Standalone CLI (`crates/cli`) posting to the production API
- World map with static SVG (removed D3/topojson, −409 KB bundle)
- RDAP-based domain registration lookup (replaced whois)
- TLD availability check in domain scanner
- IP geolocation via ipapi.co
- Null-MX detection for email validation
- XposedOrNot and optional HIBP breach lookups for email
- 52+ platform username scanner with verified/unverified/not_found status
- GitHub star count handler with 5-minute in-memory cache

### Changed
- All API endpoints now POST with JSON body (never expose data in URLs)
- CORS restricted to `https://agamotto-osint.vercel.app` only
- Rate limiting: 20–30 req/min per IP endpoint
- CSP: `script-src 'self'`, `connect-src 'self'`, fonts self-hosted
- Fonts self-hosted (removed Google Fonts CDN dependency)
- `is_safe_ip` extended to block CGNAT, TEST-NET-1/2/3, benchmarking, reserved, NAT64, IPv4-mapped IPv6 and unique-local IPv6 ranges

### Fixed
- API 404s: handlers moved to `api/*.rs` flat files with unique `[[bin]]` names per Vercel Rust spec
- CLI phone command now sends `phone` key (was `number`)

### Removed
- Python API handlers (`api/domain.py`, `api/email.py`, `api/phone.py`, `api/stars.py`, `api/username.py`)
- AbstractAPI key that was hardcoded in `index.html`
- D3, topojson, countries-110m bundle from frontend
- Supabase/database code (AGAMOTTO stores nothing)
