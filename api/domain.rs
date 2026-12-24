use agamotto_core::{cors::allowed_origin, rate};
use futures::future::join_all;
use hickory_resolver::{
    config::{ResolverConfig, CLOUDFLARE},
    net::runtime::TokioRuntimeProvider,
    proto::rr::{RData, RecordType},
    TokioResolver,
};
use http_body_util::BodyExt;
use hyper::StatusCode;
use serde_json::{json, Value};
use std::{net::IpAddr, str::FromStr, time::Duration};
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

const BLOCKED_HOSTS: &[&str] = &["localhost", "metadata.google.internal", "metadata.internal"];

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
    if !rate::check(&ip, 20, Duration::from_secs(60)) {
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

    let domain = match body
        .get("domain")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_lowercase())
    {
        Some(s) if !s.is_empty() && agamotto_core::validate::is_valid_domain(&s) => s,
        _ => {
            return build_resp(
                StatusCode::BAD_REQUEST,
                json!({"error":"Invalid domain"}),
                &origin,
            )
        }
    };

    let result = scan_domain(&domain).await;
    if result.get("error").and_then(|v| v.as_str()) == Some("blocked") {
        return build_resp(StatusCode::FORBIDDEN, result, &origin);
    }
    build_resp(StatusCode::OK, result, &origin)
}

async fn scan_domain(domain: &str) -> Value {
    if BLOCKED_HOSTS.contains(&domain) {
        return json!({"error":"blocked","reason":"blocked host"});
    }

    let resolver = mk_resolver();

    let a_ips = resolve_a(&resolver, domain).await;
    let aaaa_ips = resolve_aaaa(&resolver, domain).await;

    for addr in a_ips.iter().chain(aaaa_ips.iter()) {
        if !is_safe_ip(addr) {
            return json!({"error":"blocked","reason":"private IP"});
        }
    }

    let ip = a_ips.first().cloned();
    let all_ips: Vec<String> = a_ips.iter().chain(aaaa_ips.iter()).cloned().collect();
    let dns_error = all_ips.is_empty();

    let (dns_rec, rdap_data, ip_info_data, reachable, tld_results) = tokio::join!(
        dns_records(&resolver, domain, &a_ips, &aaaa_ips),
        rdap_lookup(domain),
        ip_info(ip.as_deref()),
        check_reachable(&all_ips),
        tld_checks(domain),
    );

    json!({
        "dns": dns_rec,
        "rdap": rdap_data,
        "ip": ip,
        "ip_info": ip_info_data,
        "reachable": reachable,
        "tlds": tld_results,
        "dns_error": dns_error
    })
}

fn mk_resolver() -> TokioResolver {
    TokioResolver::builder_tokio()
        .and_then(|b| b.build())
        .unwrap_or_else(|_| {
            TokioResolver::builder_with_config(
                ResolverConfig::udp_and_tcp(&CLOUDFLARE),
                TokioRuntimeProvider::default(),
            )
            .build()
            .expect("Cloudflare resolver must build")
        })
}

async fn resolve_a(resolver: &TokioResolver, domain: &str) -> Vec<String> {
    resolver
        .ipv4_lookup(domain)
        .await
        .map(|r| {
            r.answers()
                .iter()
                .filter_map(|rec| match &rec.data {
                    RData::A(a) => Some(a.0.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

async fn resolve_aaaa(resolver: &TokioResolver, domain: &str) -> Vec<String> {
    resolver
        .ipv6_lookup(domain)
        .await
        .map(|r| {
            r.answers()
                .iter()
                .filter_map(|rec| match &rec.data {
                    RData::AAAA(a) => Some(a.0.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

async fn dns_records(
    resolver: &TokioResolver,
    domain: &str,
    a_ips: &[String],
    aaaa_ips: &[String],
) -> Value {
    let mut rec = serde_json::Map::new();
    if !a_ips.is_empty() {
        rec.insert("A".into(), json!(a_ips));
    }
    if !aaaa_ips.is_empty() {
        rec.insert("AAAA".into(), json!(aaaa_ips));
    }

    let (mx, ns, txt, soa, cname) = tokio::join!(
        async {
            resolver
                .mx_lookup(domain)
                .await
                .ok()
                .map(|r| {
                    r.answers()
                        .iter()
                        .filter_map(|rec| match &rec.data {
                            RData::MX(mx) => {
                                let s = mx.exchange.to_string();
                                Some(s.trim_end_matches('.').to_string())
                            }
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        },
        async {
            resolver
                .ns_lookup(domain)
                .await
                .ok()
                .map(|r| {
                    r.answers()
                        .iter()
                        .filter_map(|rec| match &rec.data {
                            RData::NS(ns) => {
                                let s = ns.0.to_string();
                                Some(s.trim_end_matches('.').to_string())
                            }
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        },
        async {
            resolver
                .txt_lookup(domain)
                .await
                .ok()
                .map(|r| {
                    r.answers()
                        .iter()
                        .filter_map(|rec| match &rec.data {
                            RData::TXT(txt) => Some(txt.to_string()),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        },
        async {
            resolver
                .soa_lookup(domain)
                .await
                .ok()
                .map(|r| {
                    r.answers()
                        .iter()
                        .filter_map(|rec| match &rec.data {
                            RData::SOA(soa) => {
                                let s = soa.mname.to_string();
                                Some(s.trim_end_matches('.').to_string())
                            }
                            _ => None,
                        })
                        .next()
                        .into_iter()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        },
        async {
            resolver
                .lookup(domain, RecordType::CNAME)
                .await
                .ok()
                .map(|r| {
                    r.answers()
                        .iter()
                        .filter_map(|rec| match &rec.data {
                            RData::CNAME(c) => {
                                let s = c.0.to_string();
                                Some(s.trim_end_matches('.').to_string())
                            }
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        },
    );

    if !mx.is_empty() {
        rec.insert("MX".into(), json!(mx));
    }
    if !ns.is_empty() {
        rec.insert("NS".into(), json!(ns));
    }
    if !txt.is_empty() {
        rec.insert("TXT".into(), json!(txt));
    }
    if !soa.is_empty() {
        rec.insert("SOA".into(), json!(soa));
    }
    if !cname.is_empty() {
        rec.insert("CNAME".into(), json!(cname));
    }

    Value::Object(rec)
}

async fn rdap_lookup(domain: &str) -> Option<Value> {
    let resp = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .redirect(reqwest::redirect::Policy::limited(3))
        .build()
        .ok()?
        .get(format!("https://rdap.org/domain/{domain}"))
        .header("Accept", "application/rdap+json,application/json")
        .header("User-Agent", "agamotto-osint/1.0")
        .send()
        .await
        .ok()?;
    if resp.status().as_u16() != 200 {
        return None;
    }
    let d: Value = resp.json().await.ok()?;
    if d.to_string().len() > 1_048_576 {
        return None;
    }
    Some(d)
}

async fn ip_info(ip: Option<&str>) -> Option<Value> {
    let ip = ip?;
    if !is_safe_ip(ip) {
        return None;
    }
    let resp = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .ok()?
        .get(format!("https://ipapi.co/{ip}/json/"))
        .send()
        .await
        .ok()?;
    if resp.status().as_u16() != 200 {
        return None;
    }
    resp.json::<Value>().await.ok()
}

async fn check_reachable(ips: &[String]) -> bool {
    for ip in ips.iter().take(2) {
        if !is_safe_ip(ip) {
            continue;
        }
        for port in [443u16, 80] {
            let addr = format!("{ip}:{port}");
            if tokio::time::timeout(
                Duration::from_secs(4),
                tokio::net::TcpStream::connect(&addr),
            )
            .await
            .is_ok_and(|r| r.is_ok())
            {
                return true;
            }
        }
    }
    false
}

async fn tld_checks(domain: &str) -> Value {
    let parts: Vec<&str> = domain.split('.').collect();
    let base_name = if parts.len() >= 2 {
        parts[parts.len() - 2]
    } else {
        parts[0]
    };
    let current_tld = if parts.len() >= 2 {
        format!(".{}", parts[parts.len() - 1])
    } else {
        String::new()
    };

    let check_tlds = [
        ".com", ".net", ".org", ".io", ".co", ".info", ".dev", ".app", ".xyz", ".online",
    ];

    let resolver = mk_resolver();

    let futures: Vec<_> = check_tlds
        .iter()
        .filter(|&&tld| tld != current_tld)
        .map(|&tld| {
            let name = format!("{base_name}{tld}");
            let resolver = &resolver;
            async move {
                let status =
                    match tokio::time::timeout(Duration::from_secs(3), resolver.ipv4_lookup(&name))
                        .await
                    {
                        Ok(Ok(_)) => "registered",
                        Ok(Err(e)) if format!("{e}").contains("NXDOMAIN") => "no_dns",
                        _ => "unknown",
                    };
                (name, status)
            }
        })
        .collect();

    let mut results = serde_json::Map::new();
    for (name, status) in join_all(futures).await {
        results.insert(name, json!(status));
    }
    Value::Object(results)
}

fn is_safe_ip(addr: &str) -> bool {
    let ip = match IpAddr::from_str(addr) {
        Ok(ip) => ip,
        Err(_) => return false,
    };
    if ip.is_loopback() || ip.is_unspecified() || ip.is_multicast() {
        return false;
    }
    match ip {
        IpAddr::V4(v4) => {
            if v4.is_private() || v4.is_link_local() || v4.is_broadcast() {
                return false;
            }
            let o = v4.octets();
            // 0.0.0.0/8
            if o[0] == 0 {
                return false;
            }
            // 100.64.0.0/10 — CGNAT (RFC 6598)
            if o[0] == 100 && o[1] >= 64 && o[1] <= 127 {
                return false;
            }
            // 192.0.0.0/24 — IETF Protocol Assignments
            if o[0] == 192 && o[1] == 0 && o[2] == 0 {
                return false;
            }
            // 192.0.2.0/24 — TEST-NET-1 (RFC 5737)
            if o[0] == 192 && o[1] == 0 && o[2] == 2 {
                return false;
            }
            // 192.88.99.0/24 — 6to4 Relay (deprecated)
            if o[0] == 192 && o[1] == 88 && o[2] == 99 {
                return false;
            }
            // 198.18.0.0/15 — Benchmarking (RFC 2544)
            if o[0] == 198 && (o[1] == 18 || o[1] == 19) {
                return false;
            }
            // 198.51.100.0/24 — TEST-NET-2
            if o[0] == 198 && o[1] == 51 && o[2] == 100 {
                return false;
            }
            // 203.0.113.0/24 — TEST-NET-3
            if o[0] == 203 && o[1] == 0 && o[2] == 113 {
                return false;
            }
            // 240.0.0.0/4 — Reserved for future use
            if o[0] >= 240 {
                return false;
            }
            true
        }
        IpAddr::V6(v6) => {
            let seg = v6.segments();
            // fc00::/7 — unique local (fc00:: and fd00::)
            if (seg[0] & 0xFE00) == 0xFC00 {
                return false;
            }
            // fe80::/10 — link-local
            if (seg[0] & 0xFFC0) == 0xFE80 {
                return false;
            }
            // 64:ff9b::/96 — NAT64 prefix (RFC 6052)
            if seg[0] == 0x0064 && seg[1] == 0xFF9B && seg[2] == 0 && seg[3] == 0 && seg[4] == 0 {
                return false;
            }
            // ::ffff:0:0/96 — IPv4-mapped IPv6 (RFC 4291)
            if seg[0] == 0
                && seg[1] == 0
                && seg[2] == 0
                && seg[3] == 0
                && seg[4] == 0
                && seg[5] == 0xFFFF
            {
                return false;
            }
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_safe_ip;

    #[test]
    fn resolver_has_nameservers() {
        use hickory_resolver::config::{ResolverConfig, CLOUDFLARE};
        use hickory_resolver::system_conf::read_system_conf;
        let config = read_system_conf()
            .map(|(c, _)| c)
            .unwrap_or_else(|_| ResolverConfig::udp_and_tcp(&CLOUDFLARE));
        assert!(
            !config.name_servers().is_empty(),
            "resolver must have at least one name server"
        );
    }

    #[test]
    fn private_ipv4_blocked() {
        assert!(!is_safe_ip("10.0.0.1"));
        assert!(!is_safe_ip("192.168.1.1"));
        assert!(!is_safe_ip("172.16.0.1"));
        assert!(!is_safe_ip("172.31.255.255"));
    }

    #[test]
    fn loopback_blocked() {
        assert!(!is_safe_ip("127.0.0.1"));
        assert!(!is_safe_ip("::1"));
    }

    #[test]
    fn cgnat_blocked() {
        assert!(!is_safe_ip("100.64.0.1"));
        assert!(!is_safe_ip("100.127.255.255"));
    }

    #[test]
    fn test_nets_blocked() {
        assert!(!is_safe_ip("192.0.2.1")); // TEST-NET-1
        assert!(!is_safe_ip("198.51.100.1")); // TEST-NET-2
        assert!(!is_safe_ip("203.0.113.1")); // TEST-NET-3
        assert!(!is_safe_ip("198.18.0.1")); // benchmarking
        assert!(!is_safe_ip("198.19.255.255"));
    }

    #[test]
    fn zero_slash8_blocked() {
        assert!(!is_safe_ip("0.0.0.1"));
        assert!(!is_safe_ip("0.255.255.255"));
    }

    #[test]
    fn reserved_blocked() {
        assert!(!is_safe_ip("240.0.0.1"));
        assert!(!is_safe_ip("255.255.255.0"));
    }

    #[test]
    fn ipv6_private_blocked() {
        assert!(!is_safe_ip("fc00::1"));
        assert!(!is_safe_ip("fd12:3456::1")); // fc00::/7
        assert!(!is_safe_ip("fe80::1")); // link-local
        assert!(!is_safe_ip("64:ff9b::1.2.3.4")); // NAT64
    }

    #[test]
    fn ipv4_mapped_ipv6_blocked() {
        assert!(!is_safe_ip("::ffff:192.168.1.1"));
        assert!(!is_safe_ip("::ffff:10.0.0.1"));
    }

    #[test]
    fn public_ips_allowed() {
        assert!(is_safe_ip("8.8.8.8"));
        assert!(is_safe_ip("1.1.1.1"));
        assert!(is_safe_ip("93.184.216.34")); // example.com
        assert!(is_safe_ip("2606:2800:21f:cb07:6820:80da:af6b:8b2c")); // example.com IPv6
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
