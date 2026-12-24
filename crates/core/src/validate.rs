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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_emails() {
        assert!(is_valid_email("user@example.com"));
        assert!(is_valid_email("test+tag@sub.domain.org"));
        assert!(is_valid_email("a@b.io"));
    }

    #[test]
    fn invalid_emails() {
        assert!(!is_valid_email("notanemail"));
        assert!(!is_valid_email("@example.com"));
        assert!(!is_valid_email("user@"));
        assert!(!is_valid_email("user..name@example.com")); // double dot
        assert!(!is_valid_email("user/name@example.com"));  // slash
        assert!(!is_valid_email(""));
    }

    #[test]
    fn valid_domains() {
        assert!(is_valid_domain("example.com"));
        assert!(is_valid_domain("sub.example.co.uk"));
        assert!(is_valid_domain("my-site.io"));
        assert!(is_valid_domain("xn--nxasmq6b.com")); // punycode
    }

    #[test]
    fn invalid_domains() {
        assert!(!is_valid_domain("localhost"));
        assert!(!is_valid_domain("example"));
        assert!(!is_valid_domain("example..com")); // double dot
        assert!(!is_valid_domain("example.com/path")); // slash
        assert!(!is_valid_domain(""));
        assert!(!is_valid_domain(&"a".repeat(254))); // too long
    }

    #[test]
    fn valid_usernames() {
        assert!(is_valid_username("torvalds"));
        assert!(is_valid_username("user-name"));
        assert!(is_valid_username("user.name"));
        assert!(is_valid_username("user_123"));
    }

    #[test]
    fn invalid_usernames() {
        assert!(!is_valid_username(""));
        assert!(!is_valid_username("."));
        assert!(!is_valid_username(".."));
        assert!(!is_valid_username("user name")); // space
        assert!(!is_valid_username(&"a".repeat(51))); // too long
    }
}
