use agamotto_api::{scan::scan_username, types::Status};
use reqwest::Client;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::HashMap, sync::{Arc, Mutex}, time::{Duration, Instant}};
use once_cell::sync::Lazy;
use regex::Regex;
use vercel_runtime::{run, Body, Error, Request, Response};

static USERNAME_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[A-Za-z0-9._-]{1,50}$").unwrap());
static HTTP_CLIENT: Lazy<Client> = Lazy::new(|| {
    Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .unwrap()
});

// In-memory rate limiter: 30 req/min per IP
struct RateLimiter {
    counts: HashMap<String, (u32, Instant)>,
}

impl RateLimiter {
    fn new() -> Self { Self { counts: HashMap::new() } }
    fn check(&mut self, ip: &str, limit: u32, window_secs: u64) -> bool {
        let now = Instant::now();
        let entry = self.counts.entry(ip.to_string()).or_insert((0, now));
        if now.duration_since(entry.1).as_secs() >= window_secs {
            *entry = (0, now);
        }
        if entry.0 >= limit { return false; }
        entry.0 += 1;
        true
    }
}

static RATE_LIMITER: Lazy<Arc<Mutex<RateLimiter>>> = Lazy::new(|| {
    Arc::new(Mutex::new(RateLimiter::new()))
});

#[derive(Deserialize)]
struct Req { username: Option<String> }

fn cors_headers(req: &Request) -> Vec<(&'static str, String)> {
    let allowed = std::env::var("ALLOWED_ORIGIN").unwrap_or_default();
    let origin = req.headers().get("origin")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let mut hdrs = vec![
        ("Access-Control-Allow-Methods", "POST, OPTIONS".into()),
        ("Access-Control-Allow-Headers", "Content-Type".into()),
        ("Content-Type", "application/json".into()),
    ];
    if !allowed.is_empty() && origin == allowed {
        hdrs.push(("Access-Control-Allow-Origin", allowed));
        hdrs.push(("Vary", "Origin".into()));
    }
    hdrs
}

fn json_response(status: u16, body: Value, req: &Request) -> Result<Response<Body>, Error> {
    let cors = cors_headers(req);
    let mut builder = Response::builder().status(status);
    for (k, v) in cors {
        builder = builder.header(k, v);
    }
    Ok(builder.body(Body::Text(body.to_string()))?)
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(handler).await
}

async fn handler(req: Request) -> Result<Response<Body>, Error> {
    // Handle OPTIONS preflight
    if req.method() == "OPTIONS" {
        return json_response(204, Value::Null, &req);
    }
    if req.method() != "POST" {
        return json_response(405, json!({"error": "Method not allowed"}), &req);
    }

    // Rate limit by IP
    let ip = req.headers().get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown")
        .split(',')
        .next()
        .unwrap_or("unknown")
        .trim()
        .to_string();

    {
        let mut rl = RATE_LIMITER.lock().unwrap();
        if !rl.check(&ip, 30, 60) {
            return json_response(429, json!({"error": "Rate limit exceeded"}), &req);
        }
    }

    // Parse body
    let body_bytes = match req.body() {
        Body::Text(s) => s.as_bytes().to_vec(),
        Body::Binary(b) => b.clone(),
        Body::Empty => vec![],
    };
    let parsed: Req = serde_json::from_slice(&body_bytes)
        .unwrap_or(Req { username: None });

    let raw = match parsed.username {
        Some(u) => u.trim().trim_start_matches('@').to_string(),
        None => return json_response(400, json!({"error": "Missing username"}), &req),
    };

    if !USERNAME_RE.is_match(&raw) {
        return json_response(400, json!({"error": "Invalid username"}), &req);
    }

    // Scan
    let results = scan_username(&raw, &HTTP_CLIENT).await;

    let summary = json!({
        "found": results.iter().filter(|r| r.status == Status::Found).count(),
        "not_found": results.iter().filter(|r| r.status == Status::NotFound).count(),
        "unverified": results.iter().filter(|r| r.status == Status::Unverified).count(),
    });

    json_response(200, json!({
        "username": raw,
        "results": results,
        "summary": summary,
    }), &req)
}
