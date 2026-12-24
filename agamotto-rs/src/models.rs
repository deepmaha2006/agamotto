use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Status {
    Found,
    NotFound,
    Unknown,
    RateLimited,
    Error,
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Status::Found => write!(f, "FOUND"),
            Status::NotFound => write!(f, "NOT_FOUND"),
            Status::Unknown => write!(f, "UNKNOWN"),
            Status::RateLimited => write!(f, "RATE_LIMITED"),
            Status::Error => write!(f, "ERROR"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteResult {
    pub site_name: String,
    pub url: String,
    pub status: Status,
    pub category: String,
    pub response_time: f64,
    pub http_code: Option<u16>,
    pub error: Option<String>,
    pub is_nsfw: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsernameResult {
    pub username: String,
    pub found: Vec<SiteResult>,
    pub not_found: Vec<SiteResult>,
    pub unknown: Vec<SiteResult>,
    pub errors: Vec<SiteResult>,
    pub scan_time: f64,
    pub total_sites: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmailBreachEntry {
    pub name: String,
    pub domain: String,
    pub breach_date: String,
    pub description: String,
    pub data_classes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SocialProfile {
    pub site_name: String,
    pub url: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmailResult {
    pub email: String,
    pub valid: bool,
    pub domain: String,
    pub provider: String,
    pub free_provider: bool,
    pub disposable: bool,
    pub gravatar_url: Option<String>,
    pub breaches: Vec<EmailBreachEntry>,
    pub social_profiles: Vec<SocialProfile>,
    pub associated_usernames: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[allow(dead_code)]
pub struct PhoneResult {
    pub number: String,
    pub is_valid: bool,
    pub is_possible: bool,
    pub formatted_e164: String,
    pub formatted_national: String,
    pub formatted_international: String,
    pub country_code: String,
    pub country_name: String,
    pub region: String,
    pub carrier: String,
    pub line_type: String,
    pub whatsapp: Option<bool>,
    pub telegram: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DnsRecord {
    pub record_type: String,
    pub value: String,
    pub ttl: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DomainResult {
    pub domain: String,
    pub ip_address: Option<String>,
    pub country: String,
    pub org: String,
    pub isp: String,
    pub registrar: String,
    pub registered_date: String,
    pub expiry_date: String,
    pub updated_date: String,
    pub name_servers: Vec<String>,
    pub dns_records: Vec<DnsRecord>,
    pub technologies: Vec<String>,
    pub headers: std::collections::HashMap<String, String>,
    pub certificates: Vec<String>,
    pub web_archive_count: Option<u64>,
    pub whois_raw: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[allow(dead_code)]
pub struct WebMention {
    pub url: String,
    pub text: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[allow(dead_code)]
pub struct PersonResult {
    pub name: String,
    pub location: String,
    pub email_patterns: Vec<String>,
    pub social_profiles: Vec<SocialProfile>,
    pub web_mentions: Vec<WebMention>,
    pub images: Vec<String>,
    pub age_range: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExifData {
    pub make: Option<String>,
    pub model: Option<String>,
    pub software: Option<String>,
    pub datetime: Option<String>,
    pub gps_lat: Option<f64>,
    pub gps_lon: Option<f64>,
    pub gps_altitude: Option<f64>,
    pub dimensions: Option<String>,
    pub format: Option<String>,
    pub file_size: Option<u64>,
    pub md5: Option<String>,
    pub sha256: Option<String>,
    pub phash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ImageOsintResult {
    pub image_url: String,
    pub mode: String,
    pub exif: Option<ExifData>,
    pub search_urls: std::collections::HashMap<String, String>,
    pub saucenao_results: Vec<serde_json::Value>,
}

/// Site definition from data/sites.json
#[derive(Debug, Clone, Deserialize)]
pub struct SiteDef {
    pub url: String,
    #[serde(rename = "urlProbe")]
    pub url_probe: Option<String>,
    #[serde(rename = "errorType")]
    pub error_type: String,
    #[serde(rename = "errorCode")]
    pub error_code: Option<u16>,
    #[serde(rename = "errorMsg")]
    pub error_msg: Option<String>,
    pub category: String,
    #[serde(rename = "isNSFW")]
    pub is_nsfw: bool,
    #[serde(rename = "regexCheck")]
    pub regex_check: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

pub type SitesDb = std::collections::HashMap<String, SiteDef>;
