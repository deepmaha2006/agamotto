use std::env;

pub fn allowed_origin() -> String {
    env::var("ALLOWED_ORIGIN").unwrap_or_else(|_| "https://agamotto-osint.vercel.app".into())
}

/// Returns `Some(origin)` if the request origin is allowed, else `None`.
pub fn check_origin(origin: &str) -> Option<&str> {
    let allowed = allowed_origin();
    if origin == allowed {
        Some(origin)
    } else {
        None
    }
}
