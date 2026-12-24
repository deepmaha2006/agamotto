use agamotto_core::{cors::allowed_origin, rate};
use http_body_util::BodyExt;
use hyper::StatusCode;
use once_cell::sync::Lazy;
use phonenumbers_rs::{
    format::{format_number, PhoneNumberFormat},
    geodata::{carrier_name_for_number, country_name_for_number, description_for_number},
    parse,
    region_meta::PhoneNumberType,
    validation::{is_possible_number, is_valid_number, number_type, region_code_for_number},
};
use regex::Regex;
use serde_json::{json, Value};
use std::time::Duration;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

static INDIA_MOBILE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\+91[6-9]\d{9}$").unwrap());

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    let origin = req
        .headers()
        .get("origin")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    if req.method() == "OPTIONS" {
        return options_resp(&origin);
    }

    let ip = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    if !rate::check(&ip, 30, Duration::from_secs(60)) {
        return build_resp(
            StatusCode::TOO_MANY_REQUESTS,
            json!({"error":"Too many requests"}),
            &origin,
        );
    }

    let allowed = allowed_origin();
    if !origin.is_empty() && origin != allowed {
        return build_resp(StatusCode::FORBIDDEN, json!({"error":"Forbidden"}), &origin);
    }

    let ct = req
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !ct.contains("application/json") {
        return build_resp(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            json!({"error":"Content-Type must be application/json"}),
            &origin,
        );
    }

    let raw = req
        .into_body()
        .collect()
        .await
        .map(|b| b.to_bytes().to_vec())
        .unwrap_or_default();
    if raw.len() > 2048 {
        return build_resp(
            StatusCode::PAYLOAD_TOO_LARGE,
            json!({"error":"Request body too large"}),
            &origin,
        );
    }
    let body: Value = match serde_json::from_slice(&raw) {
        Ok(v) => v,
        Err(_) => {
            return build_resp(
                StatusCode::BAD_REQUEST,
                json!({"error":"Invalid JSON"}),
                &origin,
            )
        }
    };
    if !body.is_object() {
        return build_resp(
            StatusCode::BAD_REQUEST,
            json!({"error":"Body must be a JSON object"}),
            &origin,
        );
    }

    let raw_phone = match body
        .get("phone")
        .or_else(|| body.get("p"))
        .and_then(|v| v.as_str())
    {
        Some(s) if !s.trim().is_empty() && s.trim().len() <= 20 => s.trim().to_string(),
        _ => {
            return build_resp(
                StatusCode::BAD_REQUEST,
                json!({"error":"Invalid phone number"}),
                &origin,
            )
        }
    };

    let result = analyze_phone(&raw_phone).await;
    build_resp(StatusCode::OK, result, &origin)
}

async fn analyze_phone(raw: &str) -> Value {
    let normalized = if raw.starts_with('+') {
        raw.to_string()
    } else {
        format!("+{raw}")
    };

    let pn = match parse(&normalized, None, false) {
        Ok(p) => p,
        Err(e) => {
            return json!({
                "valid": false, "format_text": "Invalid number",
                "e164": normalized, "intl": normalized, "national": normalized,
                "line_type": null, "carrier_name": null, "country": null,
                "iso": null, "dial": null, "note": format!("Could not parse number: {e}")
            })
        }
    };

    let is_valid = is_valid_number(&pn);
    let is_possible = is_possible_number(&pn);
    let e164 = format_number(&pn, PhoneNumberFormat::E164);
    let intl = format_number(&pn, PhoneNumberFormat::International);
    let national = format_number(&pn, PhoneNumberFormat::National);
    let pn_type = number_type(&pn);
    let line_type = type_label(pn_type);
    let iso = region_code_for_number(&pn).unwrap_or("").to_string();
    let country_name = country_name_for_number(&pn, "en", None, None);
    let country_name = if country_name.is_empty() {
        iso.clone()
    } else {
        country_name
    };
    let dial = format!("+{}", pn.country_code.unwrap_or(0));
    let raw_carrier = {
        let c = carrier_name_for_number(&pn, "en", None, None);
        if c.is_empty() || c.to_lowercase() == "unknown" {
            None
        } else {
            Some(c)
        }
    };
    let geocode_location = {
        let d = description_for_number(&pn, "en", None, None);
        if d.trim().is_empty() {
            None
        } else {
            Some(d)
        }
    };
    let india_mobile = INDIA_MOBILE_RE.is_match(&e164);
    let format_text = if is_valid {
        "Valid number format"
    } else if is_possible {
        "Possibly valid format"
    } else {
        "Invalid number"
    };

    let twilio_sid = std::env::var("TWILIO_ACCOUNT_SID").unwrap_or_default();
    let twilio_token = std::env::var("TWILIO_AUTH_TOKEN").unwrap_or_default();
    let (line_type, carrier_name, twilio_info) =
        if !twilio_sid.is_empty() && !twilio_token.is_empty() && is_valid {
            match twilio_lookup(&e164, &twilio_sid, &twilio_token).await {
                Some((t_type, t_carrier, mcc, mnc)) => {
                    let lt = t_type.unwrap_or_else(|| line_type.unwrap_or("").to_string());
                    let cn = t_carrier.map(|c| format!("{c} (live lookup)"));
                    let ti = json!({ "mobile_country_code": mcc, "mobile_network_code": mnc });
                    (Some(lt), cn, Some(ti))
                }
                None => (
                    line_type.map(str::to_string),
                    raw_carrier.map(|c| format!("{c} (original network, may have been ported)")),
                    None,
                ),
            }
        } else {
            (
                line_type.map(str::to_string),
                raw_carrier.map(|c| format!("{c} (original network, may have been ported)")),
                None,
            )
        };

    json!({
        "valid": is_valid, "format_text": format_text,
        "e164": e164, "intl": intl, "national": national,
        "line_type": line_type, "carrier_name": carrier_name,
        "country": country_name, "iso": iso, "dial": dial,
        "india_mobile": india_mobile, "geocode_location": geocode_location,
        "twilio": twilio_info, "registration": "not verified"
    })
}

fn type_label(t: PhoneNumberType) -> Option<&'static str> {
    match t {
        PhoneNumberType::Mobile => Some("Mobile"),
        PhoneNumberType::FixedLine => Some("Landline"),
        PhoneNumberType::FixedLineOrMobile => Some("Mobile / Landline"),
        PhoneNumberType::TollFree => Some("Toll-Free"),
        PhoneNumberType::PremiumRate => Some("Premium Rate"),
        PhoneNumberType::Voip => Some("VoIP"),
        _ => None,
    }
}

async fn twilio_lookup(
    e164: &str,
    sid: &str,
    token: &str,
) -> Option<(
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
)> {
    let url =
        format!("https://lookups.twilio.com/v2/PhoneNumbers/{e164}?Fields=line_type_intelligence");
    let d: Value = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .ok()?
        .get(&url)
        .basic_auth(sid, Some(token))
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    let lti = d
        .get("line_type_intelligence")
        .and_then(|v| v.as_object())?;
    let t_type = lti.get("type").and_then(|v| v.as_str()).map(|s| {
        s.replace('_', " ")
            .split_whitespace()
            .map(|w| {
                let mut c = w.chars();
                c.next()
                    .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(" ")
    });
    let carrier = lti
        .get("carrier_name")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let mcc = lti
        .get("mobile_country_code")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let mnc = lti
        .get("mobile_network_code")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    Some((t_type, carrier, mcc, mnc))
}

// ── tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::analyze_phone;

    #[tokio::test]
    async fn india_mobile_valid() {
        let r = analyze_phone("+919829012345").await;
        assert_eq!(r["valid"], true);
        assert_eq!(r["iso"], "IN");
        assert_eq!(r["dial"], "+91");
        assert!(r["e164"].as_str().unwrap_or("").starts_with("+91"));
        assert_eq!(r["india_mobile"], true);
    }

    #[tokio::test]
    async fn us_number_valid() {
        let r = analyze_phone("+14155552671").await;
        assert_eq!(r["valid"], true);
        assert_eq!(r["iso"], "US");
        assert_eq!(r["dial"], "+1");
    }

    #[tokio::test]
    async fn invalid_number() {
        let r = analyze_phone("+0000000").await;
        assert_eq!(r["valid"], false);
    }
}

// ── helpers ──────────────────────────────────────────────────────────────────

fn build_resp(
    status: StatusCode,
    body: Value,
    origin: &str,
) -> Result<Response<ResponseBody>, Error> {
    let allowed = allowed_origin();
    let mut b = Response::builder()
        .status(status)
        .header("Content-Type", "application/json")
        .header("Access-Control-Allow-Methods", "POST, OPTIONS");
    if origin == allowed {
        b = b
            .header("Access-Control-Allow-Origin", origin)
            .header("Vary", "Origin");
    }
    Ok(b.body(ResponseBody::from(body.to_string()))?)
}

fn options_resp(origin: &str) -> Result<Response<ResponseBody>, Error> {
    let allowed = allowed_origin();
    let mut b = Response::builder()
        .status(StatusCode::NO_CONTENT)
        .header("Access-Control-Allow-Methods", "POST, OPTIONS")
        .header("Access-Control-Allow-Headers", "Content-Type");
    if origin == allowed {
        b = b
            .header("Access-Control-Allow-Origin", origin)
            .header("Vary", "Origin");
    }
    Ok(b.body(ResponseBody::from(""))?)
}
