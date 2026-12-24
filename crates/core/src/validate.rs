use once_cell::sync::Lazy;
use regex::Regex;

static EMAIL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)^[A-Za-z0-9!#$%&'*+=?^_`{|}~.\-]{1,64}@[A-Za-z0-9]([A-Za-z0-9.\-]{0,250})\.[A-Za-z]{2,}$").unwrap()
});

static DOMAIN_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^(?:[a-z0-9](?:[a-z0-9\-]{0,61}[a-z0-9])?\.)+[a-z]{2,}$").unwrap()
});

static USERNAME_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^[A-Za-z0-9._\-]{1,50}$").unwrap()
});

pub fn is_valid_email(s: &str) -> bool {
    !s.contains('/') && !s.contains("..") && EMAIL_RE.is_match(s)
}

pub fn is_valid_domain(s: &str) -> bool {
    !s.contains('/') && !s.contains("..") && s.len() <= 253 && DOMAIN_RE.is_match(s)
}

pub fn is_valid_username(s: &str) -> bool {
    s != "." && s != ".." && USERNAME_RE.is_match(s)
}
