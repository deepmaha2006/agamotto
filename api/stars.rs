use agamotto_core::cors::allowed_origin;
use hyper::StatusCode;
use once_cell::sync::Lazy;
use serde_json::json;
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

const REPO: &str = "deepmaha2006/agamotto";
const CACHE_TTL: Duration = Duration::from_secs(300);

struct Cache {
    count: Option<u64>,
    ts: Option<Instant>,
}

static CACHE: Lazy<Mutex<Cache>> = Lazy::new(|| {
    Mutex::new(Cache {
        count: None,
        ts: None,
    })
});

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

    let count = get_star_count().await;
    let body = json!({ "count": count, "repo": format!("https://github.com/{REPO}") });
    build_resp(StatusCode::OK, body, &origin)
}

async fn get_star_count() -> Option<u64> {
    {
        let cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let (Some(c), Some(ts)) = (cache.count, cache.ts) {
            if ts.elapsed() < CACHE_TTL {
                return Some(c);
            }
        }
    }

    let result = reqwest::Client::builder()
        .user_agent("OSINT/1.0")
        .build()
        .ok()?
        .get(format!("https://api.github.com/repos/{REPO}"))
        .header("Accept", "application/vnd.github.v3+json")
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .ok()?
        .json::<serde_json::Value>()
        .await
        .ok()?
        .get("stargazers_count")
        .and_then(|v| v.as_u64());

    if let Some(c) = result {
        let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        cache.count = Some(c);
        cache.ts = Some(Instant::now());
    } else {
        let cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        return cache.count;
    }
    result
}

fn build_resp(
    status: StatusCode,
    body: serde_json::Value,
    origin: &str,
) -> Result<Response<ResponseBody>, Error> {
    let allowed = allowed_origin();
    let mut b = Response::builder()
        .status(status)
        .header("Content-Type", "application/json")
        .header("Access-Control-Allow-Methods", "GET, OPTIONS");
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
        .header("Access-Control-Allow-Methods", "GET, OPTIONS");
    if origin == allowed {
        b = b
            .header("Access-Control-Allow-Origin", origin)
            .header("Vary", "Origin");
    }
    Ok(b.body(ResponseBody::from(""))?)
}
