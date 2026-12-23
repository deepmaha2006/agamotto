use colored::*;

use crate::models::{DomainResult, EmailResult, ImageOsintResult, UsernameResult};

pub fn print_username_results(result: &UsernameResult, show_not_found: bool) {
    println!();
    println!("  {} {}", "─".repeat(60).dimmed(), "");

    // Print by category
    let mut last_cat = String::new();
    for site in &result.found {
        if site.category != last_cat {
            println!();
            println!("  {}  {}", "▸".bright_green(), site.category.to_uppercase().bright_cyan());
            last_cat = site.category.clone();
        }
        println!("  {}  {}  {}",
            "✓".bright_green(),
            pad(&site.site_name, 25).bright_white(),
            site.url.dimmed(),
        );
    }

    if show_not_found && !result.not_found.is_empty() {
        println!();
        println!("  {}  {}", "▸".dimmed(), "NOT FOUND".dimmed());
        for site in &result.not_found {
            println!("  {}  {}",
                "✗".dimmed(),
                pad(&site.site_name, 25).dimmed(),
            );
        }
    }

    println!();
    println!("  {}", "─".repeat(60).dimmed());
}

pub fn print_email_results(result: &EmailResult) {
    println!();
    section("Email Information");
    kv("Address",   &result.email);
    kv("Domain",    &result.domain);
    kv("Provider",  &result.provider);
    kv("Free",      &bool_str(result.free_provider));
    kv("Disposable",&bool_str(result.disposable));

    if let Some(ref g) = result.gravatar_url {
        kv("Gravatar", g);
    }

    if !result.associated_usernames.is_empty() {
        section("Likely Usernames");
        for u in &result.associated_usernames {
            println!("  {}  {}", "·".dimmed(), u.bright_white());
        }
    }

    if !result.breaches.is_empty() {
        section("Data Breaches");
        for b in &result.breaches {
            println!("  {}  {}  {}",
                "⚠".yellow(),
                b.name.bright_red(),
                if b.breach_date.is_empty() { "".to_string() } else { format!("({})", b.breach_date).dimmed().to_string() },
            );
        }
    } else {
        println!("  {}  No breaches found", "✓".green());
    }
    println!();
}

pub fn print_domain_results(result: &DomainResult) {
    println!();
    section("Domain Information");
    kv("Domain",    &result.domain);
    if let Some(ref ip) = result.ip_address { kv("IP Address", ip); }
    if !result.country.is_empty()   { kv("Country",    &result.country); }
    if !result.org.is_empty()       { kv("Org",        &result.org); }
    if !result.isp.is_empty()       { kv("ISP",        &result.isp); }
    if !result.registrar.is_empty() { kv("Registrar",  &result.registrar); }
    if !result.registered_date.is_empty() { kv("Registered", &result.registered_date); }
    if !result.expiry_date.is_empty()     { kv("Expires",    &result.expiry_date); }

    if !result.name_servers.is_empty() {
        section("Name Servers");
        for ns in &result.name_servers {
            println!("  {}  {}", "·".dimmed(), ns.bright_white());
        }
    }

    if !result.dns_records.is_empty() {
        section("DNS Records");
        for r in &result.dns_records {
            println!("  {}  {}  {}",
                pad(&r.record_type, 6).cyan(),
                r.value.bright_white(),
                format!("(TTL {})", r.ttl).dimmed(),
            );
        }
    }

    if !result.technologies.is_empty() {
        section("Technologies");
        for t in &result.technologies {
            println!("  {}  {}", "·".dimmed(), t.bright_white());
        }
    }
    println!();
}

pub fn print_image_results(result: &ImageOsintResult) {
    println!();
    section("Image Analysis");
    kv("Mode", &result.mode);
    if !result.image_url.is_empty() { kv("URL", &result.image_url); }

    if let Some(ref exif) = result.exif {
        section("File Info");
        if let Some(ref f)  = exif.format    { kv("Format",   f); }
        if let Some(ref d)  = exif.dimensions { kv("Size",    d); }
        if let Some(sz)     = exif.file_size  { kv("Bytes",   &sz.to_string()); }
        if let Some(ref h)  = exif.md5        { kv("MD5",     h); }
        if let Some(ref h)  = exif.sha256     { kv("SHA256",  &h[..16].to_string()); }
        if let Some(ref m)  = exif.make       { kv("Camera",  m); }
        if let Some(ref mo) = exif.model      { kv("Model",   mo); }
        if let Some(ref dt) = exif.datetime   { kv("DateTime",dt); }
        if let Some(ref sw) = exif.software   { kv("Software",sw); }
        if let Some(lat)    = exif.gps_lat {
            if let Some(lon) = exif.gps_lon {
                kv("GPS", &format!("{:.6}, {:.6}", lat, lon));
                println!("        https://www.openstreetmap.org/?mlat={:.6}&mlon={:.6}", lat, lon);
            }
        }
    }

    if !result.search_urls.is_empty() {
        section("Reverse Image Search");
        let mut urls: Vec<_> = result.search_urls.iter().collect();
        urls.sort_by_key(|(k, _)| k.as_str());
        for (name, url) in urls {
            println!("  {}  {}  {}", "·".dimmed(), pad(name, 20).bright_cyan(), url.dimmed());
        }
    }
    println!();
}

pub fn save_csv(result: &UsernameResult, path: &str) -> anyhow::Result<()> {
    let mut out = String::from("site,url,category,status,time_ms\n");
    for s in &result.found {
        out.push_str(&format!("{},{},{},{},{:.0}\n",
            csv_escape(&s.site_name), csv_escape(&s.url),
            csv_escape(&s.category), s.status,
            s.response_time * 1000.0,
        ));
    }
    std::fs::write(path, out)?;
    Ok(())
}

fn section(title: &str) {
    println!();
    println!("  {}  {}", "▸".bright_green(), title.bright_cyan().bold());
}

fn kv(key: &str, val: &str) {
    println!("  {}  {}", pad(key, 12).dimmed(), val.bright_white());
}

fn bool_str(b: bool) -> String {
    if b { "Yes".to_string() } else { "No".to_string() }
}

fn pad(s: &str, width: usize) -> String {
    if s.len() >= width { s.to_string() }
    else { format!("{}{}", s, " ".repeat(width - s.len())) }
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}
