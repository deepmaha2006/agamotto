use anyhow::Result;
use reqwest::Client;

use crate::models::{EmailBreachEntry, EmailResult, SocialProfile};
use crate::scanner::AsyncScanner;

static FREE_PROVIDERS: &[&str] = &[
    "gmail.com","yahoo.com","hotmail.com","outlook.com","live.com",
    "icloud.com","protonmail.com","proton.me","tutanota.com","zoho.com",
    "aol.com","mail.com","yandex.com","yandex.ru","gmx.com","gmx.de",
];
static DISPOSABLE: &[&str] = &[
    "mailinator.com","guerrillamail.com","10minutemail.com","throwam.com",
    "tempmail.com","fakeinbox.com","sharklasers.com","guerrillamailblock.com",
    "grr.la","dispostable.com","trashmail.com","yopmail.com",
];

pub async fn scan_email(
    email: &str,
    scanner: &AsyncScanner,
    client: &Client,
) -> Result<EmailResult> {
    let (user, domain) = email
        .rsplit_once('@')
        .ok_or_else(|| anyhow::anyhow!("invalid email address"))?;

    let free_provider = FREE_PROVIDERS.iter().any(|&p| p == domain);
    let disposable = DISPOSABLE.iter().any(|&p| p == domain);

    // Gravatar check
    let gravatar_url = check_gravatar(email, client).await;

    // XposedOrNot breach lookup
    let breaches = check_breaches(email, client).await.unwrap_or_default();

    // Derive usernames from email
    let associated_usernames = derive_usernames(user);

    // Provider detection
    let provider = detect_provider(domain);

    Ok(EmailResult {
        email: email.to_string(),
        valid: !email.is_empty() && email.contains('@') && email.contains('.'),
        domain: domain.to_string(),
        provider,
        free_provider,
        disposable,
        gravatar_url,
        breaches,
        social_profiles: vec![],
        associated_usernames,
    })
}

fn detect_provider(domain: &str) -> String {
    match domain {
        "gmail.com" | "googlemail.com" => "Google Gmail".to_string(),
        "yahoo.com" | "yahoo.co.uk" | "yahoo.fr" => "Yahoo Mail".to_string(),
        "hotmail.com" | "outlook.com" | "live.com" | "msn.com" => "Microsoft Outlook".to_string(),
        "icloud.com" | "me.com" | "mac.com" => "Apple iCloud".to_string(),
        "protonmail.com" | "proton.me" | "pm.me" => "Proton Mail".to_string(),
        "tutanota.com" | "tuta.io" => "Tutanota".to_string(),
        _ => format!("Custom ({})", domain),
    }
}

fn derive_usernames(user: &str) -> Vec<String> {
    let lower = user.to_lowercase();
    let mut names = vec![lower.clone()];
    // Strip common separators
    let clean: String = lower.chars().filter(|c| c.is_alphanumeric()).collect();
    if clean != lower { names.push(clean.clone()); }
    // Split on separators
    for sep in &['.', '_', '-', '+'] {
        if lower.contains(*sep) {
            let parts: Vec<&str> = lower.split(*sep).collect();
            if parts.len() >= 2 {
                names.push(format!("{}{}", parts[0], parts[1]));
                names.push(parts[0].to_string());
            }
        }
    }
    names.dedup();
    names.into_iter().take(5).collect()
}

async fn check_gravatar(email: &str, client: &Client) -> Option<String> {
    let digest = format!("{:x}", md5::compute(email.trim().to_lowercase().as_bytes()));
    let url = format!("https://www.gravatar.com/avatar/{}?d=404&s=200", digest);
    match client.head(&url).send().await {
        Ok(resp) if resp.status().is_success() => Some(url),
        _ => None,
    }
}

async fn check_breaches(
    email: &str,
    client: &Client,
) -> Result<Vec<EmailBreachEntry>> {
    let url = format!("https://api.xposedornot.com/v1/check-email/{}",
                      urlencoding::encode(email));
    let resp = client
        .get(&url)
        .header("User-Agent", "NexusOSINT/2.0")
        .send()
        .await?;

    if !resp.status().is_success() {
        return Ok(vec![]);
    }

    let json: serde_json::Value = resp.json().await?;
    let mut entries = Vec::new();

    if let Some(breaches) = json.get("BreachMetrics").and_then(|b| b.as_array()) {
        for b in breaches.iter().take(1) {
            if let Some(list) = b.get("domain").and_then(|d| d.as_array()) {
                for item in list {
                    let name = item.get("breachID")
                        .or_else(|| item.get("domain"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("Unknown");
                    entries.push(EmailBreachEntry {
                        name: name.to_string(),
                        domain: name.to_string(),
                        breach_date: item.get("year").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        description: String::new(),
                        data_classes: vec![],
                    });
                }
            }
        }
    }

    // Also try the simpler format
    if entries.is_empty() {
        if let Some(arr) = json.get("breaches").and_then(|v| v.as_array()) {
            for b in arr {
                let name = b.as_str().unwrap_or("Unknown");
                entries.push(EmailBreachEntry {
                    name: name.to_string(),
                    domain: String::new(),
                    breach_date: String::new(),
                    description: String::new(),
                    data_classes: vec![],
                });
            }
        }
    }

    Ok(entries)
}
