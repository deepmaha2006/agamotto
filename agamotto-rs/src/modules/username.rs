use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use anyhow::Result;
use tokio::sync::mpsc;

use crate::models::{SiteDef, SiteResult, SitesDb, Status, UsernameResult};
use crate::scanner::{AsyncScanner, ScanTask};

pub fn load_sites() -> Result<SitesDb> {
    let path = find_sites_json()?;
    let content = std::fs::read_to_string(path)?;
    let db: SitesDb = serde_json::from_str(&content)?;
    Ok(db)
}

fn find_sites_json() -> Result<std::path::PathBuf> {
    // Try relative to the executable, then relative to cwd
    let candidates = [
        Path::new("data/sites.json").to_path_buf(),
        Path::new("../data/sites.json").to_path_buf(),
        {
            let mut p = std::env::current_exe()?;
            p.pop(); p.push("data/sites.json"); p
        },
        {
            let mut p = std::env::current_exe()?;
            p.pop(); p.pop(); p.push("data/sites.json"); p
        },
    ];
    for c in &candidates {
        if c.exists() {
            return Ok(c.clone());
        }
    }
    anyhow::bail!("sites.json not found — run nexus from the project root")
}

pub fn filter_sites(
    db: &SitesDb,
    categories: Option<&[String]>,
    nsfw: bool,
    tags: Option<&[String]>,
) -> SitesDb {
    db.iter()
        .filter(|(_, site)| {
            if !nsfw && site.is_nsfw { return false; }
            if let Some(cats) = categories {
                if !cats.is_empty() && !cats.iter().any(|c| c == &site.category) {
                    return false;
                }
            }
            if let Some(want_tags) = tags {
                if !want_tags.is_empty() && !want_tags.iter().any(|t| site.tags.contains(t)) {
                    return false;
                }
            }
            true
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

pub fn build_tasks(username: &str, sites: &SitesDb) -> Vec<ScanTask> {
    sites
        .iter()
        .map(|(name, site)| ScanTask {
            site_name: name.clone(),
            url: site.url.replace("{username}", username),
            url_probe: site.url_probe.as_ref().map(|u| u.replace("{username}", username)),
            error_type: site.error_type.clone(),
            error_code: site.error_code,
            error_msg: site.error_msg.clone(),
            category: site.category.clone(),
            is_nsfw: site.is_nsfw,
            regex_check: site.regex_check.clone(),
        })
        .collect()
}

pub fn validate_username(username: &str) -> Result<()> {
    if username.is_empty() {
        anyhow::bail!("username cannot be empty");
    }
    if username.len() > 64 {
        anyhow::bail!("username too long (max 64 chars)");
    }
    if !username.chars().all(|c| c.is_alphanumeric() || "._-".contains(c)) {
        anyhow::bail!("username contains invalid characters (a-z, 0-9, . _ - only)");
    }
    Ok(())
}

pub async fn scan_username(
    username: &str,
    scanner: &AsyncScanner,
    categories: Option<Vec<String>>,
    nsfw: bool,
    progress_tx: Option<mpsc::UnboundedSender<SiteResult>>,
) -> Result<UsernameResult> {
    validate_username(username)?;

    let all_sites = load_sites()?;
    let sites = filter_sites(
        &all_sites,
        categories.as_deref(),
        nsfw,
        None,
    );
    let tasks = build_tasks(username, &sites);
    let total = tasks.len();

    let start = std::time::Instant::now();
    let results = scanner.scan_sites(tasks, progress_tx).await;
    let elapsed = start.elapsed().as_secs_f64();

    let mut found = Vec::new();
    let mut not_found = Vec::new();
    let mut unknown = Vec::new();
    let mut errors = Vec::new();

    for r in results {
        match r.status {
            Status::Found => found.push(r),
            Status::NotFound => not_found.push(r),
            Status::RateLimited | Status::Unknown => unknown.push(r),
            Status::Error => errors.push(r),
        }
    }
    found.sort_by(|a, b| a.category.cmp(&b.category));

    Ok(UsernameResult {
        username: username.to_string(),
        found,
        not_found,
        unknown,
        errors,
        scan_time: elapsed,
        total_sites: total,
    })
}
