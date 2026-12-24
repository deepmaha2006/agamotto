use reqwest::Client;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::HashMap, sync::{Arc, Mutex}, time::{Duration, Instant}};
use once_cell::sync::Lazy;
use regex::Regex;
use futures::future::join_all;
use vercel_runtime::{run, Body, Error, Request, Response};

static EMAIL_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[^@\s]{1,64}@[^@\s]{1,253}$").unwrap());
static HTTP_CLIENT: Lazy<Client> = Lazy::new(|| {
    Client::builder()
        .timeout(Duration::from_secs(8))
        .user_agent("agamotto-osint/1.0")
        .build()
        .unwrap()
});

struct RateLimiter { counts: HashMap<String, (u32, Instant)> }
impl RateLimiter {
    fn new() -> Self { Self { counts: HashMap::new() } }
    fn check(&mut self, ip: &str, limit: u32, window_secs: u64) -> bool {
        let now = Instant::now();
        let entry = self.counts.entry(ip.to_string()).or_insert((0, now));
        if now.duration_since(entry.1).as_secs() >= window_secs { *entry = (0, now); }
        if entry.0 >= limit { return false; }
        entry.0 += 1;
        true
    }
}
static RATE_LIMITER: Lazy<Arc<Mutex<RateLimiter>>> = Lazy::new(|| Arc::new(Mutex::new(RateLimiter::new())));

static DISPOSABLE_DOMAINS: Lazy<std::collections::HashSet<&'static str>> = Lazy::new(|| {
    ["mailinator.com","guerrillamail.com","10minutemail.com","tempmail.com",
     "throwam.com","yopmail.com","dispostable.com"].iter().cloned().collect()
});

fn md5_hex(s: &str) -> String {
    let digest = md5::compute(s.as_bytes());
    format!("{:x}", digest)
}

#[derive(Deserialize)]
struct Req { email: Option<String> }

async fn get_json(client: &Client, url: &str) -> (u16, Value) {
    match tokio::time::timeout(Duration::from_secs(7), client.get(url).send()).await {
        Ok(Ok(r)) => {
            let status = r.status().as_u16();
            let body = r.json::<Value>().await.unwrap_or(Value::Null);
            (status, body)
        }
        _ => (0, Value::Null),
    }
}

async fn get_json_with_headers(client: &Client, url: &str, headers: Vec<(&str, &str)>) -> (u16, Value) {
    let mut req = client.get(url);
    for (k, v) in headers { req = req.header(k, v); }
    match tokio::time::timeout(Duration::from_secs(7), req.send()).await {
        Ok(Ok(r)) => {
            let status = r.status().as_u16();
            let body = r.json::<Value>().await.unwrap_or(Value::Null);
            (status, body)
        }
        _ => (0, Value::Null),
    }
}

async fn scan_email(email: &str) -> Value {
    let at = email.find('@').unwrap();
    let user = &email[..at];
    let domain = &email[at + 1..];
    let email_lc = email.to_lowercase();
    let hash = md5_hex(email_lc.trim());
    let enc = urlencoding::encode(email).to_string();

    let hibp_key = std::env::var("HIBP_API_KEY").unwrap_or_default();

    // Fire all checks in parallel
    let futs: Vec<std::pin::Pin<Box<dyn std::future::Future<Output = (&str, u16, Value)> + Send>>> = vec![
        Box::pin(async {
            let (s, v) = get_json(&HTTP_CLIENT, &format!("https://en.gravatar.com/{hash}.json")).await;
            ("gravatar", s, v)
        }),
        Box::pin(async {
            let url = format!("https://api.github.com/search/users?q={enc}+in:email");
            let (s, v) = get_json_with_headers(&HTTP_CLIENT, &url, vec![("Accept","application/vnd.github.v3+json")]).await;
            ("gh_user", s, v)
        }),
        Box::pin(async {
            let url = format!("https://api.github.com/search/commits?q=author-email:{enc}&per_page=3");
            let (s, v) = get_json_with_headers(&HTTP_CLIENT, &url, vec![("Accept","application/vnd.github.cloak-preview+json")]).await;
            ("gh_commit", s, v)
        }),
        Box::pin(async {
            let url = format!("https://keybase.io/_/api/1.0/user/lookup.json?emails={enc}");
            let (s, v) = get_json(&HTTP_CLIENT, &url).await;
            ("keybase", s, v)
        }),
        Box::pin(async {
            let url = format!("https://keys.openpgp.org/vks/v1/by-email/{enc}");
            let (s, v) = get_json(&HTTP_CLIENT, &url).await;
            ("pgp", s, v)
        }),
        Box::pin(async {
            let url = format!("https://api.xposedornot.com/v1/check-email/{enc}");
            let (s, v) = get_json(&HTTP_CLIENT, &url).await;
            ("xon", s, v)
        }),
        Box::pin(async {
            let url = format!("https://api.mailcheck.ai/email/{enc}");
            let (s, v) = get_json(&HTTP_CLIENT, &url).await;
            ("mc", s, v)
        }),
    ];

    let mut all_futs = futs;
    if !hibp_key.is_empty() {
        let key = hibp_key.clone();
        let enc2 = enc.clone();
        all_futs.push(Box::pin(async move {
            let url = format!("https://haveibeenpwned.com/api/v3/breachedaccount/{enc2}?truncateResponse=false");
            let (s, v) = get_json_with_headers(&HTTP_CLIENT, &url, vec![
                ("hibp-api-key", &key),
                ("user-agent", "OSINT/1.0"),
            ]).await;
            ("hibp", s, v)
        }));
    }

    let results = join_all(all_futs).await;
    let map: HashMap<&str, (u16, Value)> = results.into_iter().map(|(k, s, v)| (k, (s, v))).collect();

    let mut confirmed: Vec<Value> = Vec::new();
    let mut validation = json!({});

    // Gravatar
    if let Some((200, v)) = map.get("gravatar") {
        if let Some(entry) = v.pointer("/entry/0") {
            let url = entry.get("profileUrl")
                .and_then(Value::as_str)
                .unwrap_or(&format!("https://gravatar.com/{hash}"))
                .to_string();
            confirmed.push(json!({"name":"Gravatar","cat":"SOCIAL","url":url,"note":"Profile linked to this email"}));
        }
    }

    // GitHub user search
    let mut seen_gh: std::collections::HashSet<String> = std::collections::HashSet::new();
    if let Some((200, v)) = map.get("gh_user") {
        if let Some(items) = v.get("items").and_then(Value::as_array) {
            for item in items {
                let login = item.get("login").and_then(Value::as_str).unwrap_or("").to_string();
                seen_gh.insert(login.to_lowercase());
                let url = item.get("html_url").and_then(Value::as_str).unwrap_or("").to_string();
                confirmed.push(json!({"name":"GitHub","cat":"CODE","url":url,"note":format!("Account @{login} has this email in their public profile")}));
            }
        }
    }

    // GitHub commit search
    if let Some((200, v)) = map.get("gh_commit") {
        if let Some(items) = v.get("items").and_then(Value::as_array) {
            for item in items {
                let author = item.get("author").unwrap_or(&Value::Null);
                let login = author.get("login").and_then(Value::as_str).unwrap_or("").to_string();
                if !login.is_empty() && !seen_gh.contains(&login.to_lowercase()) {
                    seen_gh.insert(login.to_lowercase());
                    let url = author.get("html_url").and_then(Value::as_str)
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| format!("https://github.com/{login}"));
                    confirmed.push(json!({"name":"GitHub","cat":"CODE","url":url,"note":format!("Account @{login} authored commits with this email")}));
                }
            }
        }
    }

    // Keybase
    if let Some((200, v)) = map.get("keybase") {
        let them = v.get("them");
        let uname: Option<String> = them.and_then(|t| {
            if let Some(arr) = t.as_array() {
                arr.first()?.pointer("/basics/username")?.as_str().map(|s| s.to_string())
            } else {
                t.pointer("/basics/username")?.as_str().map(|s| s.to_string())
            }
        });
        if let Some(u) = uname {
            confirmed.push(json!({"name":"Keybase","cat":"SOCIAL","url":format!("https://keybase.io/{u}"),"note":format!("Account @{u} linked to this email")}));
        }
    }

    // OpenPGP
    if let Some((200, _)) = map.get("pgp") {
        confirmed.push(json!({"name":"OpenPGP (keys.openpgp.org)","cat":"SECURITY","url":format!("https://keys.openpgp.org/search?q={enc}"),"note":"PGP public key registered for this email"}));
    }

    // XposedOrNot
    if let Some((200, v)) = map.get("xon") {
        let breaches = v.get("breaches").or_else(|| v.get("BreachMetrics"));
        if let Some(b) = breaches {
            if !b.is_null() && !(b.as_array().map(|a| a.is_empty()).unwrap_or(false)) {
                let count = b.as_array().map(|a| a.len().to_string()).unwrap_or("some".into());
                confirmed.push(json!({"name":"XposedOrNot (breach data)","cat":"SECURITY","url":format!("https://xposedornot.com/xposed/{enc}"),"note":format!("Appears in {count} breach dataset(s) — this is NOT a registered account"),"is_breach":true}));
            }
        }
    }

    // HIBP
    if let Some((200, v)) = map.get("hibp") {
        if let Some(arr) = v.as_array() {
            if !arr.is_empty() {
                let names: Vec<&str> = arr.iter().take(5)
                    .filter_map(|b| b.get("Name").and_then(Value::as_str))
                    .collect();
                confirmed.push(json!({"name":"HaveIBeenPwned (breach data)","cat":"SECURITY","url":format!("https://haveibeenpwned.com/account/{enc}"),"note":format!("Appears in {} breach(es): {} — NOT a registered account", arr.len(), names.join(", ")),"is_breach":true}));
            }
        }
    }

    // MailCheck validation info
    if let Some((200, v)) = map.get("mc") {
        if !v.is_null() {
            validation["mailcheck"] = json!({
                "disposable": v.get("disposable").unwrap_or(&Value::Bool(false)),
                "mx": v.get("mx").unwrap_or(&Value::Bool(false)),
                "alias": v.get("alias").unwrap_or(&Value::Bool(false)),
            });
        }
    }

    // MX / domain check (DNS via hickory_resolver)
    let (has_mx, mx_err) = check_mx(domain).await;
    let is_disposable = DISPOSABLE_DOMAINS.contains(domain.to_lowercase().as_str());
    validation["mx"] = json!({
        "has_mx": has_mx,
        "is_disposable": is_disposable,
        "domain": domain,
        "error": mx_err,
    });

    json!({
        "confirmed": confirmed,
        "validation": validation,
        "user": user,
        "domain": domain,
    })
}

async fn check_mx(domain: &str) -> (Option<bool>, Option<String>) {
    use hickory_resolver::{TokioAsyncResolver, config::*};
    let resolver = TokioAsyncResolver::tokio(ResolverConfig::cloudflare(), ResolverOpts::default());
    match tokio::time::timeout(Duration::from_secs(4), resolver.mx_lookup(domain)).await {
        Ok(Ok(mx)) => (Some(mx.iter().count() > 0), None),
        Ok(Err(e)) => (Some(false), Some(e.to_string())),
        Err(_) => (None, Some("timeout".into())),
    }
}

fn cors_headers(req: &Request) -> Vec<(&'static str, String)> {
    let allowed = std::env::var("ALLOWED_ORIGIN").unwrap_or_default();
    let origin = req.headers().get("origin").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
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
    let mut builder = Response::builder().status(status);
    for (k, v) in cors_headers(req) { builder = builder.header(k, v); }
    Ok(builder.body(Body::Text(body.to_string()))?)
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(handler).await
}

async fn handler(req: Request) -> Result<Response<Body>, Error> {
    if req.method() == "OPTIONS" { return json_response(204, Value::Null, &req); }
    if req.method() != "POST" { return json_response(405, json!({"error":"Method not allowed"}), &req); }

    let ip = req.headers().get("x-forwarded-for")
        .and_then(|v| v.to_str().ok()).unwrap_or("unknown")
        .split(',').next().unwrap_or("unknown").trim().to_string();
    {
        let mut rl = RATE_LIMITER.lock().unwrap();
        if !rl.check(&ip, 20, 60) { return json_response(429, json!({"error":"Rate limit exceeded"}), &req); }
    }

    let body_bytes = match req.body() {
        Body::Text(s) => s.as_bytes().to_vec(),
        Body::Binary(b) => b.clone(),
        Body::Empty => vec![],
    };
    let parsed: Req = serde_json::from_slice(&body_bytes).unwrap_or(Req { email: None });
    let raw = match parsed.email {
        Some(e) => e.trim().to_lowercase(),
        None => return json_response(400, json!({"error":"Missing email"}), &req),
    };
    if !EMAIL_RE.is_match(&raw) { return json_response(400, json!({"error":"Invalid email address"}), &req); }

    let result = scan_email(&raw).await;
    json_response(200, result, &req)
}
