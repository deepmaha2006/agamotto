use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Found,
    NotFound,
    Unverified,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformResult {
    pub name: String,
    pub cat: String,
    pub status: Status,
    pub url: Option<String>,
    pub reason: Option<String>,
}

impl PlatformResult {
    pub fn not_found(name: impl Into<String>, cat: impl Into<String>) -> Self {
        Self { name: name.into(), cat: cat.into(), status: Status::NotFound, url: None, reason: None }
    }

    pub fn found(name: impl Into<String>, cat: impl Into<String>, url: impl Into<String>) -> Self {
        Self { name: name.into(), cat: cat.into(), status: Status::Found, url: Some(url.into()), reason: None }
    }

    pub fn unverified(name: impl Into<String>, cat: impl Into<String>, url: Option<String>, reason: Option<String>) -> Self {
        Self { name: name.into(), cat: cat.into(), status: Status::Unverified, url, reason }
    }
}

/// Only allow http/https URLs
pub fn safe_url(url: Option<String>) -> Option<String> {
    url.filter(|u| u.starts_with("https://") || u.starts_with("http://"))
}

#[derive(Debug, Clone)]
pub struct ScanResults {
    pub results: Vec<PlatformResult>,
}
