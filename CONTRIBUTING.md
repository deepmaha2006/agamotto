# Contributing to AGAMOTTO

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/your-username/agamotto`
3. Install Rust: https://rustup.rs
4. Run `cargo check` to verify the workspace builds

## Project Structure

```
api/              Vercel serverless functions, one Rust file per endpoint
  domain.rs       Domain scan handler
  email.rs        Email OSINT handler
  phone.rs        Phone number handler
  stars.rs        GitHub star count handler
  username.rs     Username scanner handler
crates/
  core/           Shared CORS, rate-limiting and input validation
  cli/            Standalone CLI binary (package: agamotto)
static/           Frontend HTML, CSS, JavaScript, fonts and images
docs/             Screenshot and other repository assets
```

## Making Changes

- Keep one feature or fix per pull request
- Run `cargo check` and `cargo test` before submitting
- For frontend changes, test in a browser with CSP headers enabled
- Never hardcode API keys; use environment variables

## Environment Variables

See `.env.example` for the full list. Required for local testing:

```
ALLOWED_ORIGIN=http://localhost:5500
```

## Pull Request Guidelines

- Branch from `main`
- Use a descriptive branch name: `fix/cors-header`, `feat/mastodon-check`
- One commit per logical change
- Link any relevant issue in the PR description

## Reporting Bugs

Open a GitHub issue using the bug report template.
