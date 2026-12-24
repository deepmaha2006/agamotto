use agamotto_api::platform::{PLATFORMS, evaluate};
use agamotto_api::types::Status;
use serde_json::Value;

fn platform(name: &str) -> &'static agamotto_api::platform::PlatformDef {
    PLATFORMS.iter().find(|p| p.name == name).expect("platform not found")
}

fn fixture(path: &str) -> Value {
    let s = std::fs::read_to_string(format!("tests/fixtures/{path}")).unwrap();
    serde_json::from_str(&s).unwrap()
}

// --- GitHub ---

#[test]
fn github_found() {
    let def = platform("GitHub");
    let body = fixture("github_torvalds.json");
    let result = evaluate(def, "torvalds", 200, &body);
    assert_eq!(result.status, Status::Found);
    assert_eq!(result.url.as_deref(), Some("https://github.com/torvalds"));
}

#[test]
fn github_not_found_404() {
    let def = platform("GitHub");
    let body = fixture("github_notfound.json");
    let result = evaluate(def, "xyzzy_no_such_user_99999", 404, &body);
    assert_eq!(result.status, Status::NotFound);
}

#[test]
fn github_rate_limited_429() {
    let def = platform("GitHub");
    let result = evaluate(def, "someone", 429, &Value::Null);
    assert_eq!(result.status, Status::Unverified);
    assert_eq!(result.reason.as_deref(), Some("rate_limited"));
}

#[test]
fn github_server_error_500() {
    let def = platform("GitHub");
    let result = evaluate(def, "someone", 500, &Value::Null);
    assert_eq!(result.status, Status::Unverified);
    assert_eq!(result.reason.as_deref(), Some("http_500"));
}

// --- GitLab ---

#[test]
fn gitlab_found() {
    let def = platform("GitLab");
    let body = fixture("gitlab_torvalds.json");
    let result = evaluate(def, "torvalds", 200, &body);
    assert_eq!(result.status, Status::Found);
    assert!(result.url.as_deref().unwrap().starts_with("https://gitlab.com/"));
}

#[test]
fn gitlab_empty_array_is_not_found() {
    let def = platform("GitLab");
    let body = serde_json::json!([]);
    let result = evaluate(def, "nosuchuser123456", 200, &body);
    assert_eq!(result.status, Status::NotFound);
}

// --- URL safety ---

#[test]
fn safe_url_allows_https() {
    use agamotto_api::types::safe_url;
    assert!(safe_url(Some("https://example.com".into())).is_some());
}

#[test]
fn safe_url_blocks_javascript() {
    use agamotto_api::types::safe_url;
    assert!(safe_url(Some("javascript:alert(1)".into())).is_none());
}

#[test]
fn safe_url_blocks_data_uri() {
    use agamotto_api::types::safe_url;
    assert!(safe_url(Some("data:text/html,<h1>XSS</h1>".into())).is_none());
}

// --- PlatformResult helpers ---

#[test]
fn not_found_result_has_no_url() {
    use agamotto_api::types::PlatformResult;
    let r = PlatformResult::not_found("Test", "CAT");
    assert!(r.url.is_none());
    assert_eq!(r.status, Status::NotFound);
}

#[test]
fn found_result_has_url() {
    use agamotto_api::types::PlatformResult;
    let r = PlatformResult::found("Test", "CAT", "https://example.com");
    assert_eq!(r.url.as_deref(), Some("https://example.com"));
    assert_eq!(r.status, Status::Found);
}

// --- Email scan helpers ---

#[test]
fn email_regex_valid() {
    let re = regex::Regex::new(r"^[^@\s]{1,64}@[^@\s]{1,253}$").unwrap();
    assert!(re.is_match("test@example.com"));
    assert!(re.is_match("user+tag@sub.domain.org"));
}

#[test]
fn email_regex_rejects_invalid() {
    let re = regex::Regex::new(r"^[^@\s]{1,64}@[^@\s]{1,253}$").unwrap();
    assert!(!re.is_match("notanemail"));
    assert!(!re.is_match("@nodomain.com"));
    assert!(!re.is_match("no space@example.com"));
    assert!(!re.is_match("two@@example.com"));
}

#[test]
fn md5_gravatar_hash() {
    // Well-known Gravatar hash: md5("test@example.com") = 55502f40dc8b7c769880b10874abc9d0
    let hash = format!("{:x}", md5::compute(b"test@example.com"));
    assert_eq!(hash, "55502f40dc8b7c769880b10874abc9d0");
}

#[test]
fn disposable_domain_check() {
    let disposable: std::collections::HashSet<&str> = ["mailinator.com", "guerrillamail.com",
        "10minutemail.com", "tempmail.com"].iter().cloned().collect();
    assert!(disposable.contains("mailinator.com"));
    assert!(!disposable.contains("gmail.com"));
}

// --- Sorting (found first) ---

#[test]
fn results_sorted_found_first() {
    use agamotto_api::types::{PlatformResult, Status};
    let mut results = vec![
        PlatformResult::not_found("A", "X"),
        PlatformResult::unverified("B", "X", None, None),
        PlatformResult::found("C", "X", "https://c.example.com"),
    ];
    results.sort_by_key(|r| match r.status {
        Status::Found => 0,
        Status::Unverified => 1,
        Status::NotFound => 2,
    });
    assert_eq!(results[0].name, "C");
    assert_eq!(results[1].name, "B");
    assert_eq!(results[2].name, "A");
}
