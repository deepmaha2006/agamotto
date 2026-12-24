use agamotto_core::{cors::allowed_origin, rate};
use hickory_resolver::{
    config::{ResolverConfig, CLOUDFLARE},
    net::runtime::TokioRuntimeProvider,
    proto::rr::RData,
    TokioResolver,
};
use http_body_util::BodyExt;
use hyper::StatusCode;
use md5::{Digest, Md5};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde_json::{json, Value};
use std::time::Duration;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

const DISPOSABLE_DOMAINS: &[&str] = &[
    "mailinator.com",
    "guerrillamail.com",
    "10minutemail.com",
    "tempmail.com",
    "throwam.com",
    "yopmail.com",
    "dispostable.com",
];

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    let origin = req
        .headers()
        .get("origin")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    if req.method() == "OPTIONS" {
        return options_resp(&origin);
    }

    let ip = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    if !rate::check(&ip, 20, Duration::from_secs(60)) {
        return build_resp(
            StatusCode::TOO_MANY_REQUESTS,
            json!({"error":"Too many requests"}),
            &origin,
        );
    }

    let allowed = allowed_origin();
    if !origin.is_empty() && origin != allowed {
        return build_resp(StatusCode::FORBIDDEN, json!({"error":"Forbidden"}), &origin);
    }

    let ct = req
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !ct.contains("application/json") {
        return build_resp(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            json!({"error":"Content-Type must be application/json"}),
            &origin,
        );
    }

    let raw = req
        .into_body()
        .collect()
        .await
        .map(|b| b.to_bytes().to_vec())
        .unwrap_or_default();
    if raw.len() > 2048 {
        return build_resp(
            StatusCode::PAYLOAD_TOO_LARGE,
            json!({"error":"Request body too large"}),
            &origin,
        );
    }
    let body: Value = match serde_json::from_slice(&raw) {
        Ok(v) => v,
        Err(_) => {
            return build_resp(
                StatusCode::BAD_REQUEST,
                json!({"error":"Invalid JSON"}),
                &origin,
            )
        }
    };
    if !body.is_object() {
        return build_resp(
            StatusCode::BAD_REQUEST,
            json!({"error":"Body must be a JSON object"}),
            &origin,
        );
    }

    let email = match body
        .get("email")
        .or_else(|| body.get("e"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_lowercase())
    {
        Some(s) if !s.is_empty() && agamotto_core::validate::is_valid_email(&s) => s,
        _ => {
            return build_resp(
                StatusCode::BAD_REQUEST,
                json!({"error":"Invalid email address"}),
                &origin,
            )
        }
    };

    let result = scan_email(&email).await;
    build_resp(StatusCode::OK, result, &origin)
}

async fn scan_email(email: &str) -> Value {
    let at = match email.find('@') {
        Some(i) => i,
        None => return json!({"confirmed":[],"validation":{},"user":"","domain":""}),
    };
    let user = &email[..at];
    let domain = &email[at + 1..];
    let mut hasher = Md5::new();
    hasher.update(email.as_bytes());
    let email_hash = hex::encode(hasher.finalize());

    let client = match reqwest::Client::builder()
        .user_agent("Mozilla/5.0 OSINT/1.0")
        .redirect(reqwest::redirect::Policy::limited(3))
        .timeout(Duration::from_secs(7))
        .build()
    {
        Ok(c) => c,
        Err(_) => return json!({"confirmed":[],"validation":{},"user":user,"domain":domain}),
    };

    let hibp_key = std::env::var("HIBP_API_KEY").unwrap_or_default();
    let eu = utf8_percent_encode(email, NON_ALPHANUMERIC).to_string();
    let hash_str = email_hash.clone();

    const SRC_TIMEOUT: Duration = Duration::from_secs(3);

    let hibp_key2 = hibp_key.clone();
    let eu2 = eu.clone();
    let client2 = client.clone();

    let (g_resp, gh_resp, ghc_resp, kb_resp, pgp_resp, xon_resp, mc_resp, hibp_resp, mx_result) = tokio::join!(
        async {
            tokio::time::timeout(
                SRC_TIMEOUT,
                client
                    .get(format!("https://en.gravatar.com/{hash_str}.json"))
                    .send(),
            )
            .await
            .ok()
            .and_then(|r| r.ok())
        },
        async {
            tokio::time::timeout(
                SRC_TIMEOUT,
                client
                    .get(format!(
                        "https://api.github.com/search/users?q={eu}+in:email"
                    ))
                    .header("Accept", "application/vnd.github.v3+json")
                    .send(),
            )
            .await
            .ok()
            .and_then(|r| r.ok())
        },
        async {
            tokio::time::timeout(
                SRC_TIMEOUT,
                client
                    .get(format!(
                        "https://api.github.com/search/commits?q=author-email:{eu}&per_page=3"
                    ))
                    .header("Accept", "application/vnd.github.cloak-preview+json")
                    .send(),
            )
            .await
            .ok()
            .and_then(|r| r.ok())
        },
        async {
            tokio::time::timeout(
                SRC_TIMEOUT,
                client
                    .get(format!(
                        "https://keybase.io/_/api/1.0/user/lookup.json?emails={eu}"
                    ))
                    .send(),
            )
            .await
            .ok()
            .and_then(|r| r.ok())
        },
        async {
            tokio::time::timeout(
                SRC_TIMEOUT,
                client
                    .get(format!("https://keys.openpgp.org/vks/v1/by-email/{eu}"))
                    .send(),
            )
            .await
            .ok()
            .and_then(|r| r.ok())
        },
        async {
            tokio::time::timeout(
                SRC_TIMEOUT,
                client
                    .get(format!("https://api.xposedornot.com/v1/check-email/{eu}"))
                    .send(),
            )
            .await
            .ok()
            .and_then(|r| r.ok())
        },
        async {
            tokio::time::timeout(
                SRC_TIMEOUT,
                client
                    .get(format!("https://api.mailcheck.ai/email/{eu}"))
                    .send(),
            )
            .await
            .ok()
            .and_then(|r| r.ok())
        },
        async move {
            if !hibp_key2.is_empty() {
                tokio::time::timeout(SRC_TIMEOUT, client2
                    .get(format!("https://haveibeenpwned.com/api/v3/breachedaccount/{eu2}?truncateResponse=false"))
                    .header("hibp-api-key", &hibp_key2)
                    .header("user-agent", "OSINT/1.0")
                    .send())
                .await
                .ok()
                .and_then(|r| r.ok())
            } else {
                None
            }
        },
        check_mx(domain),
    );

    let mut confirmed: Vec<Value> = Vec::new();

    if let Some(r) = g_resp {
        if r.status().as_u16() == 200 {
            if let Ok(d) = r.json::<Value>().await {
                if let Some(entry) = d.get("entry").and_then(|e| e.get(0)) {
                    let fallback = format!("https://gravatar.com/{hash_str}");
                    let url = entry
                        .get("profileUrl")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&fallback);
                    confirmed.push(json!({
                        "name":"Gravatar","cat":"SOCIAL","url":url,
                        "note":"Profile linked to this email"
                    }));
                }
            }
        }
    }

    let mut seen_logins: std::collections::HashSet<String> = Default::default();
    if let Some(r) = gh_resp {
        if r.status().as_u16() == 200 {
            if let Ok(d) = r.json::<Value>().await {
                if let Some(items) = d.get("items").and_then(|v| v.as_array()) {
                    for item in items {
                        let login = item.get("login").and_then(|v| v.as_str()).unwrap_or("");
                        seen_logins.insert(login.to_lowercase());
                        confirmed.push(json!({
                            "name":"GitHub","cat":"CODE",
                            "url": item.get("html_url").and_then(|v| v.as_str()),
                            "note": format!("Account @{login} has this email in their public profile")
                        }));
                    }
                }
            }
        }
    }

    if let Some(r) = ghc_resp {
        if r.status().as_u16() == 200 {
            if let Ok(d) = r.json::<Value>().await {
                if let Some(items) = d.get("items").and_then(|v| v.as_array()) {
                    for item in items {
                        if let Some(a) = item.get("author").and_then(|v| v.as_object()) {
                            let login = a.get("login").and_then(|v| v.as_str()).unwrap_or("");
                            if !login.is_empty() && !seen_logins.contains(&login.to_lowercase()) {
                                seen_logins.insert(login.to_lowercase());
                                let gh_fallback = format!("https://github.com/{login}");
                                let url = a
                                    .get("html_url")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or(&gh_fallback);
                                confirmed.push(json!({
                                    "name":"GitHub","cat":"CODE","url":url,
                                    "note": format!("Account @{login} authored commits with this email")
                                }));
                            }
                        }
                    }
                }
            }
        }
    }

    if let Some(r) = kb_resp {
        if r.status().as_u16() == 200 {
            if let Ok(d) = r.json::<Value>().await {
                if let Some(u) = extract_keybase_username(&d) {
                    confirmed.push(json!({
                        "name":"Keybase","cat":"SOCIAL",
                        "url": format!("https://keybase.io/{u}"),
                        "note": format!("Account @{u} linked to this email")
                    }));
                }
            }
        }
    }

    if let Some(r) = pgp_resp {
        if r.status().as_u16() == 200 {
            confirmed.push(json!({
                "name":"OpenPGP (keys.openpgp.org)","cat":"SECURITY",
                "url": format!("https://keys.openpgp.org/search?q={eu}"),
                "note":"PGP public key registered for this email"
            }));
        }
    }

    if let Some(r) = xon_resp {
        if r.status().as_u16() == 200 {
            if let Ok(d) = r.json::<Value>().await {
                let breaches = d.get("breaches").or_else(|| d.get("BreachMetrics"));
                if let Some(b) = breaches {
                    let count = b
                        .as_array()
                        .map(|a| a.len().to_string())
                        .unwrap_or_else(|| "some".into());
                    confirmed.push(json!({
                        "name":"XposedOrNot (breach data)","cat":"SECURITY",
                        "url": format!("https://xposedornot.com/xposed/{eu}"),
                        "note": format!("Appears in {count} breach dataset(s) — this is NOT a registered account"),
                        "is_breach": true
                    }));
                }
            }
        }
    }

    if let Some(r) = hibp_resp {
        if r.status().as_u16() == 200 {
            if let Ok(d) = r.json::<Value>().await {
                if let Some(arr) = d.as_array() {
                    if !arr.is_empty() {
                        let names: Vec<&str> = arr
                            .iter()
                            .take(5)
                            .filter_map(|b| b.get("Name").and_then(|v| v.as_str()))
                            .collect();
                        confirmed.push(json!({
                            "name":"HaveIBeenPwned (breach data)","cat":"SECURITY",
                            "url": format!("https://haveibeenpwned.com/account/{eu}"),
                            "note": format!("Appears in {} breach(es): {} — NOT a registered account",
                                arr.len(), names.join(", ")),
                            "is_breach": true
                        }));
                    }
                }
            }
        }
    }

    let mut validation = serde_json::Map::new();

    if let Some(r) = mc_resp {
        if r.status().as_u16() == 200 {
            if let Ok(d) = r.json::<Value>().await {
                validation.insert("mailcheck".into(), json!({
                    "disposable": d.get("disposable").and_then(|v| v.as_bool()).unwrap_or(false),
                    "mx": d.get("mx").and_then(|v| v.as_bool()).unwrap_or(false),
                    "alias": d.get("alias").and_then(|v| v.as_bool()).unwrap_or(false),
                }));
            }
        }
    }

    let is_disposable = DISPOSABLE_DOMAINS.contains(&domain.to_lowercase().as_str());
    let (has_mx, null_mx) = mx_result;
    validation.insert(
        "mx".into(),
        json!({
            "has_mx": has_mx,
            "null_mx": null_mx,
            "is_disposable": is_disposable,
            "domain": domain
        }),
    );

    json!({
        "confirmed": confirmed,
        "validation": Value::Object(validation),
        "user": user,
        "domain": domain
    })
}

async fn check_mx(domain: &str) -> (Option<bool>, bool) {
    let resolver = TokioResolver::builder_tokio()
        .and_then(|b| b.build())
        .unwrap_or_else(|_| {
            TokioResolver::builder_with_config(
                ResolverConfig::udp_and_tcp(&CLOUDFLARE),
                TokioRuntimeProvider::default(),
            )
            .build()
            .expect("Cloudflare resolver must build")
        });

    match resolver.mx_lookup(domain).await {
        Ok(resp) => {
            let records: Vec<_> = resp
                .answers()
                .iter()
                .filter_map(|r| match &r.data {
                    RData::MX(mx) => Some(&mx.exchange),
                    _ => None,
                })
                .collect();
            if records.len() == 1 {
                let name_str = records[0].to_string();
                let trimmed = name_str.trim_end_matches('.');
                if trimmed.is_empty() {
                    return (Some(false), true);
                }
            }
            (Some(!records.is_empty()), false)
        }
        Err(_) => (Some(false), false),
    }
}

fn extract_keybase_username(d: &Value) -> Option<String> {
    let them = d.get("them")?;
    if let Some(obj) = them.as_object() {
        return obj
            .get("basics")?
            .get("username")?
            .as_str()
            .map(str::to_string);
    }
    if let Some(arr) = them.as_array() {
        return arr
            .first()?
            .get("basics")?
            .get("username")?
            .as_str()
            .map(str::to_string);
    }
    None
}

// ── helpers ──────────────────────────────────────────────────────────────────

fn build_resp(
    status: StatusCode,
    body: Value,
    origin: &str,
) -> Result<Response<ResponseBody>, Error> {
    let allowed = allowed_origin();
    let mut b = Response::builder()
        .status(status)
        .header("Content-Type", "application/json")
        .header("Access-Control-Allow-Methods", "POST, OPTIONS");
    if origin == allowed {
        b = b
            .header("Access-Control-Allow-Origin", origin)
            .header("Vary", "Origin");
    }
    Ok(b.body(ResponseBody::from(body.to_string()))?)
}

fn options_resp(origin: &str) -> Result<Response<ResponseBody>, Error> {
    let allowed = allowed_origin();
    let mut b = Response::builder()
        .status(StatusCode::NO_CONTENT)
        .header("Access-Control-Allow-Methods", "POST, OPTIONS")
        .header("Access-Control-Allow-Headers", "Content-Type");
    if origin == allowed {
        b = b
            .header("Access-Control-Allow-Origin", origin)
            .header("Vary", "Origin");
    }
    Ok(b.body(ResponseBody::from(""))?)
}
