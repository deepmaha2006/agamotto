use anyhow::Result;
use serde_json::{json, Value};

static DIAL_CODES: &[(&str, &str, &str)] = &[
    ("+1", "US", "United States"),
    ("+1", "CA", "Canada"),
    ("+7", "RU", "Russia"),
    ("+20", "EG", "Egypt"),
    ("+27", "ZA", "South Africa"),
    ("+30", "GR", "Greece"),
    ("+31", "NL", "Netherlands"),
    ("+32", "BE", "Belgium"),
    ("+33", "FR", "France"),
    ("+34", "ES", "Spain"),
    ("+36", "HU", "Hungary"),
    ("+39", "IT", "Italy"),
    ("+40", "RO", "Romania"),
    ("+41", "CH", "Switzerland"),
    ("+43", "AT", "Austria"),
    ("+44", "GB", "United Kingdom"),
    ("+45", "DK", "Denmark"),
    ("+46", "SE", "Sweden"),
    ("+47", "NO", "Norway"),
    ("+48", "PL", "Poland"),
    ("+49", "DE", "Germany"),
    ("+51", "PE", "Peru"),
    ("+52", "MX", "Mexico"),
    ("+54", "AR", "Argentina"),
    ("+55", "BR", "Brazil"),
    ("+56", "CL", "Chile"),
    ("+57", "CO", "Colombia"),
    ("+60", "MY", "Malaysia"),
    ("+61", "AU", "Australia"),
    ("+62", "ID", "Indonesia"),
    ("+63", "PH", "Philippines"),
    ("+64", "NZ", "New Zealand"),
    ("+65", "SG", "Singapore"),
    ("+66", "TH", "Thailand"),
    ("+81", "JP", "Japan"),
    ("+82", "KR", "South Korea"),
    ("+84", "VN", "Vietnam"),
    ("+86", "CN", "China"),
    ("+90", "TR", "Turkey"),
    ("+91", "IN", "India"),
    ("+92", "PK", "Pakistan"),
    ("+94", "LK", "Sri Lanka"),
    ("+98", "IR", "Iran"),
    ("+212", "MA", "Morocco"),
    ("+213", "DZ", "Algeria"),
    ("+216", "TN", "Tunisia"),
    ("+234", "NG", "Nigeria"),
    ("+254", "KE", "Kenya"),
    ("+255", "TZ", "Tanzania"),
    ("+256", "UG", "Uganda"),
    ("+351", "PT", "Portugal"),
    ("+352", "LU", "Luxembourg"),
    ("+353", "IE", "Ireland"),
    ("+358", "FI", "Finland"),
    ("+380", "UA", "Ukraine"),
    ("+381", "RS", "Serbia"),
    ("+385", "HR", "Croatia"),
    ("+420", "CZ", "Czech Republic"),
    ("+421", "SK", "Slovakia"),
    ("+503", "SV", "El Salvador"),
    ("+506", "CR", "Costa Rica"),
    ("+507", "PA", "Panama"),
    ("+591", "BO", "Bolivia"),
    ("+593", "EC", "Ecuador"),
    ("+598", "UY", "Uruguay"),
    ("+852", "HK", "Hong Kong"),
    ("+880", "BD", "Bangladesh"),
    ("+886", "TW", "Taiwan"),
    ("+961", "LB", "Lebanon"),
    ("+962", "JO", "Jordan"),
    ("+966", "SA", "Saudi Arabia"),
    ("+971", "AE", "UAE"),
    ("+972", "IL", "Israel"),
    ("+973", "BH", "Bahrain"),
    ("+974", "QA", "Qatar"),
    ("+977", "NP", "Nepal"),
    ("+994", "AZ", "Azerbaijan"),
    ("+995", "GE", "Georgia"),
    ("+998", "UZ", "Uzbekistan"),
];

fn lookup_country(e164: &str) -> (&'static str, &'static str, &'static str) {
    // Sort by dial code length descending for greedy match
    let mut sorted: Vec<_> = DIAL_CODES.iter().collect();
    sorted.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    for (dial, iso, country) in &sorted {
        if e164.starts_with(dial) {
            return (dial, iso, country);
        }
    }
    ("+1", "US", "United States")
}

pub async fn scan_phone(e164: &str, client: &reqwest::Client) -> Result<Value> {
    let (dial, iso, country) = lookup_country(e164);
    let local = e164.trim_start_matches(dial);
    let digits_only: String = local.chars().filter(|c| c.is_ascii_digit()).collect();

    // Try abstract API (free tier) for validation — graceful fallback
    let mut carrier = "Unknown".to_string();
    let mut line_type = "Unknown".to_string();
    let mut valid = true;

    // numverify.com free tier (no key needed for format validation)
    let nv_url = format!(
        "https://phonevalidation.abstractapi.com/v1/?phone={}",
        urlencoding::encode(e164)
    );
    if let Ok(resp) = client.get(&nv_url).timeout(std::time::Duration::from_secs(5)).send().await {
        if let Ok(body) = resp.json::<Value>().await {
            if let Some(v) = body["valid"].as_bool() { valid = v; }
            if let Some(c) = body["carrier"].as_str() { carrier = c.to_string(); }
            if let Some(t) = body["type"].as_str() { line_type = t.to_string(); }
        }
    }

    // Build OSINT search links
    let truecaller = format!("https://www.truecaller.com/search/{}/{}", iso.to_lowercase(), digits_only);
    let numlookup = format!("https://www.numlookup.com/?q={}", e164.trim_start_matches('+'));
    let whitepages = format!("https://www.whitepages.com/phone/{}", e164);

    Ok(json!({
        "number": e164,
        "e164": e164,
        "local": local,
        "digits": digits_only,
        "dial_code": dial,
        "country": country,
        "iso": iso,
        "valid": valid,
        "carrier": carrier,
        "line_type": line_type,
        "osint_links": {
            "truecaller": truecaller,
            "numlookup": numlookup,
            "whitepages": whitepages
        }
    }))
}
