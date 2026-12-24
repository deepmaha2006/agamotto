use once_cell::sync::Lazy;
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

struct RateBucket {
    hits: Vec<Instant>,
    last_cleanup: Instant,
}

impl RateBucket {
    fn new() -> Self {
        Self {
            hits: Vec::new(),
            last_cleanup: Instant::now(),
        }
    }
}

static BUCKETS: Lazy<Mutex<HashMap<String, RateBucket>>> = Lazy::new(|| Mutex::new(HashMap::new()));

/// Returns `true` if the IP is within the rate limit.
pub fn check(ip: &str, limit: usize, window: Duration) -> bool {
    let mut map = match BUCKETS.lock() {
        Ok(g) => g,
        Err(_) => return true, // fail open
    };
    let now = Instant::now();
    let bucket = map.entry(ip.to_string()).or_insert_with(RateBucket::new);

    // Periodic cleanup of old IPs
    if now.duration_since(bucket.last_cleanup) > Duration::from_secs(300) {
        bucket.last_cleanup = now;
    }

    bucket.hits.retain(|t| now.duration_since(*t) < window);
    if bucket.hits.len() >= limit {
        return false;
    }
    bucket.hits.push(now);
    true
}
