# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 1.x     | ✅ Yes     |
| < 1.0   | ❌ No      |

## Reporting a Vulnerability

**Please do not report security vulnerabilities through public GitHub issues.**

Email: stutiagrawal255@gmail.com

Include:
- Description of the vulnerability
- Steps to reproduce
- Potential impact
- Suggested fix (optional)

You will receive a response within 48 hours. If confirmed, we will work on a fix and coordinate a disclosure timeline with you.

## Security Design

- All API keys are read from environment variables — never hardcoded
- Searched emails, phone numbers, and usernames are never logged or stored
- The web app never connects to localhost or any local backend
- POST requests use JSON bodies; searched data never appears in URLs or server logs
- Rate limiting is enforced per IP on every endpoint
- CORS is restricted to the production origin only
- No database or persistent storage of user queries
