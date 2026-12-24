# Contributing to AGAMOTTO

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/your-username/agamotto`
3. Install Rust: https://rustup.rs
4. Run `cargo check` to verify the workspace builds

## Project Structure

```
api/          Vercel serverless functions (Rust)
  domain/     Domain scan handler
  email/      Email OSINT handler
  phone/      Phone number handler
  stars/      GitHub star count handler
  username/   Username scanner handler
crates/
  core/       Shared CORS, rate-limit, validation logic
  cli/        Standalone CLI binary
static/       Frontend HTML/CSS/JS
```

## Making Changes

- Keep one feature/fix per pull request
- Run `cargo check` before submitting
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

Open a GitHub issue with steps to reproduce and expected vs. actual behavior.
