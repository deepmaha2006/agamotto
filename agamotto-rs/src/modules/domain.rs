use std::collections::HashMap;
use anyhow::Result;
use reqwest::Client;

use crate::models::{DnsRecord, DomainResult};

pub async fn scan_domain(target: &str, client: &Client) -> Result<DomainResult> {
    let domain = clean_domain(target);
    let mut result = DomainResult { domain: domain.clone(), ..Default::default() };

    // DNS A record lookup
    let dns_records = lookup_dns(&domain).await;
    result.dns_records = dns_records;

    // Extract IP from A records
    result.ip_address = result.dns_records.iter()
        .find(|r| r.record_type == "A")
        .map(|r| r.value.clone());

    // Fetch HTTP headers + tech detection
    let http_resp = client.get(&format!("https://{}", domain)).send().await;
    let resp_opt = match http_resp {
        Ok(r) => Some(r),
        Err(_) => client.get(&format!("http://{}", domain)).send().await.ok(),
    };
    if let Some(resp) = resp_opt {
        for (k, v) in resp.headers() {
            if let Ok(val) = v.to_str() {
                result.headers.insert(k.to_string(), val.to_string());
            }
        }
        result.technologies = detect_tech(&result.headers);
    }

    // IP geolocation via ip-api.com (free, no key)
    if let Some(ref ip) = result.ip_address.clone() {
        if let Ok(geo) = fetch_ipgeo(ip, client).await {
            result.country = geo.get("country").and_then(|v| v.as_str()).unwrap_or("").to_string();
            result.org = geo.get("org").and_then(|v| v.as_str()).unwrap_or("").to_string();
            result.isp = geo.get("isp").and_then(|v| v.as_str()).unwrap_or("").to_string();
            result.latitude = geo.get("lat").and_then(|v| v.as_f64());
            result.longitude = geo.get("lon").and_then(|v| v.as_f64());
        }
    }

    // WHOIS (best-effort)
    result.whois_raw = fetch_whois(&domain).await.unwrap_or_default();
    let whois_raw = result.whois_raw.clone();
    parse_whois_into(&whois_raw, &mut result);

    Ok(result)
}

fn clean_domain(raw: &str) -> String {
    raw.trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .split('/')
        .next()
        .unwrap_or(raw)
        .to_lowercase()
}

async fn lookup_dns(domain: &str) -> Vec<DnsRecord> {
    use hickory_resolver::TokioAsyncResolver;
    use hickory_resolver::config::{ResolverConfig, ResolverOpts};

    let mut records = Vec::new();
    let resolver = TokioAsyncResolver::tokio(
        ResolverConfig::google(),
        ResolverOpts::default(),
    );

    // A records
    if let Ok(response) = resolver.lookup_ip(domain).await {
        for ip in response.iter() {
            records.push(DnsRecord {
                record_type: if ip.is_ipv4() { "A".to_string() } else { "AAAA".to_string() },
                value: ip.to_string(),
                ttl: 300,
            });
        }
    }

    // MX records
    if let Ok(mx) = resolver.mx_lookup(domain).await {
        for r in mx.iter() {
            records.push(DnsRecord {
                record_type: "MX".to_string(),
                value: r.exchange().to_string(),
                ttl: 300,
            });
        }
    }

    // TXT records
    if let Ok(txt) = resolver.txt_lookup(domain).await {
        for r in txt.iter() {
            records.push(DnsRecord {
                record_type: "TXT".to_string(),
                value: r.to_string(),
                ttl: 300,
            });
        }
    }

    records
}

async fn fetch_ipgeo(ip: &str, client: &Client) -> Result<serde_json::Value> {
    let url = format!("http://ip-api.com/json/{}?fields=country,city,org,isp,lat,lon,as,query", ip);
    let resp = client.get(&url).send().await?;
    Ok(resp.json().await?)
}

async fn fetch_whois(domain: &str) -> Result<String> {
    let d = domain.to_string();
    let result = tokio::task::spawn_blocking(move || -> Result<String> {
        // whois-rust needs a servers.json; use the bundled one if available, else skip
        let w = whois_rust::WhoIs::from_string("{}")
            .map_err(|e| anyhow::anyhow!("whois init: {}", e))?;
        let opts = whois_rust::WhoIsLookupOptions::from_string(&d)
            .map_err(|e| anyhow::anyhow!("whois opts: {}", e))?;
        w.lookup(opts).map_err(|e| anyhow::anyhow!("whois lookup: {}", e))
    })
    .await??;
    Ok(result)
}

fn parse_whois_into(raw: &str, result: &mut DomainResult) {
    for line in raw.lines() {
        let line = line.trim();
        let lower = line.to_lowercase();
        if lower.starts_with("registrar:") {
            result.registrar = line.splitn(2, ':').nth(1).unwrap_or("").trim().to_string();
        } else if lower.starts_with("creation date:") || lower.starts_with("registered on:") {
            result.registered_date = line.splitn(2, ':').nth(1).unwrap_or("").trim().to_string();
        } else if lower.starts_with("expiry date:") || lower.starts_with("expiration date:") {
            result.expiry_date = line.splitn(2, ':').nth(1).unwrap_or("").trim().to_string();
        } else if lower.starts_with("updated date:") || lower.starts_with("last updated:") {
            result.updated_date = line.splitn(2, ':').nth(1).unwrap_or("").trim().to_string();
        } else if lower.starts_with("name server:") || lower.starts_with("nserver:") {
            let ns = line.splitn(2, ':').nth(1).unwrap_or("").trim().to_lowercase();
            if !ns.is_empty() && !result.name_servers.contains(&ns) {
                result.name_servers.push(ns);
            }
        }
    }
}

fn detect_tech(headers: &HashMap<String, String>) -> Vec<String> {
    let mut techs = Vec::new();
    let check = |key: &str, val: &str, _tech: &str| -> bool {
        headers.get(key).map(|v| v.to_lowercase().contains(val)).unwrap_or(false)
    };

    if check("server", "nginx", "Nginx") { techs.push("Nginx".to_string()); }
    if check("server", "apache", "Apache") { techs.push("Apache".to_string()); }
    if check("server", "cloudflare", "Cloudflare") { techs.push("Cloudflare".to_string()); }
    if check("server", "openresty", "OpenResty") { techs.push("OpenResty".to_string()); }
    if check("x-powered-by", "php", "PHP") { techs.push("PHP".to_string()); }
    if check("x-powered-by", "express", "Express.js") { techs.push("Express.js".to_string()); }
    if check("x-powered-by", "asp.net", "ASP.NET") { techs.push("ASP.NET".to_string()); }
    if check("x-generator", "wordpress", "WordPress") { techs.push("WordPress".to_string()); }
    if check("x-generator", "drupal", "Drupal") { techs.push("Drupal".to_string()); }
    if headers.contains_key("cf-ray") { techs.push("Cloudflare CDN".to_string()); }
    if headers.contains_key("x-vercel-id") { techs.push("Vercel".to_string()); }
    if headers.contains_key("x-amz-request-id") { techs.push("AWS".to_string()); }
    techs
}
