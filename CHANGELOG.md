# Changelog

All notable changes to AGAMOTTO are documented here.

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
- 50+ platform username scanner with verified/unverified/not_found status
- GitHub star count handler with 5-minute in-memory cache

### Changed
- All API endpoints now POST with JSON body (never expose data in URLs)
- CORS restricted to `https://agamotto-osint.vercel.app` only
- Rate limiting: 20–30 req/min per IP endpoint
- CSP: `script-src 'self'`, `connect-src 'self'`, fonts self-hosted
- Fonts self-hosted (removed Google Fonts CDN dependency)

### Fixed
- 10 bug fixes for v1.0.0 stability (see commit `39a482d`)
- Domain scan API and 404 game CSP fix
- Security hardening across all APIs

### Removed
- Python API handlers (`api/domain.py`, `api/email.py`, `api/phone.py`, `api/stars.py`, `api/username.py`)
- AbstractAPI key that was hardcoded in `index.html`
- D3, topojson, countries-110m bundle from frontend
- Supabase/database code (AGAMOTTO stores nothing)

## [0.3.0] — 2026-12-20

### Added
- Legal pages: full Privacy Policy and Terms of Use
- Security hardening pass on all API endpoints

## [0.2.0] — 2026-12-15

### Added
- Phase 2: world map performance improvements

## [0.1.0] — 2026-12-10

### Added
- Initial public release
