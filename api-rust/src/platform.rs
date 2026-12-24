use crate::types::{PlatformResult, Status, safe_url};
use serde_json::Value;

pub struct PlatformDef {
    pub name: &'static str,
    pub cat: &'static str,
    pub url_tmpl: &'static str,
    pub check: fn(&Value) -> bool,
    pub link: fn(&str, &Value) -> Option<String>,
}

fn always_found(_v: &Value) -> bool { true }

fn gh_check(v: &Value) -> bool { v.get("login").is_some() }
fn gh_link(u: &str, _v: &Value) -> Option<String> {
    Some(format!("https://github.com/{u}"))
}

fn gl_check(v: &Value) -> bool {
    v.as_array().map(|a| !a.is_empty()).unwrap_or(false)
}
fn gl_link(u: &str, v: &Value) -> Option<String> {
    v.as_array()
        .and_then(|a| a.first())
        .and_then(|r| r.get("web_url"))
        .and_then(Value::as_str)
        .map(|s| s.to_string())
        .or_else(|| Some(format!("https://gitlab.com/{u}")))
}

fn npm_check(v: &Value) -> bool { v.get("name").is_some() }
fn npm_link(u: &str, _v: &Value) -> Option<String> {
    Some(format!("https://www.npmjs.com/~{u}"))
}

fn reddit_check(v: &Value) -> bool {
    v.pointer("/data/name").is_some()
}
fn reddit_link(u: &str, _v: &Value) -> Option<String> {
    Some(format!("https://reddit.com/u/{u}"))
}

fn pypi_link(u: &str, _v: &Value) -> Option<String> {
    Some(format!("https://pypi.org/user/{u}"))
}

fn cargo_check(v: &Value) -> bool {
    v.pointer("/user/login").is_some()
}
fn cargo_link(u: &str, _v: &Value) -> Option<String> {
    Some(format!("https://crates.io/users/{u}"))
}

fn twitter_check(v: &Value) -> bool { v.get("data").is_some() }
fn twitter_link(u: &str, _v: &Value) -> Option<String> {
    Some(format!("https://twitter.com/{u}"))
}

fn keybase_check(v: &Value) -> bool {
    v.pointer("/them/0/id").is_some()
}
fn keybase_link(u: &str, _v: &Value) -> Option<String> {
    Some(format!("https://keybase.io/{u}"))
}

fn hackerone_check(v: &Value) -> bool {
    v.pointer("/data/id").is_some()
}
fn hackerone_link(u: &str, _v: &Value) -> Option<String> {
    Some(format!("https://hackerone.com/{u}"))
}

fn dockerhub_check(v: &Value) -> bool { v.get("id").is_some() }
fn dockerhub_link(u: &str, _v: &Value) -> Option<String> {
    Some(format!("https://hub.docker.com/u/{u}"))
}

fn sr_ht_check(v: &Value) -> bool { v.get("name").is_some() }
fn sr_ht_link(u: &str, _v: &Value) -> Option<String> {
    Some(format!("https://sr.ht/~{u}"))
}

pub static PLATFORMS: &[PlatformDef] = &[
    PlatformDef { name: "GitHub",    cat: "CODE",   url_tmpl: "https://api.github.com/users/{u}",                   check: gh_check,         link: gh_link        },
    PlatformDef { name: "GitLab",    cat: "CODE",   url_tmpl: "https://gitlab.com/api/v4/users?username={u}",       check: gl_check,         link: gl_link        },
    PlatformDef { name: "NPM",       cat: "CODE",   url_tmpl: "https://registry.npmjs.org/-/user/org.couchdb.user:{u}", check: npm_check,     link: npm_link       },
    PlatformDef { name: "Reddit",    cat: "SOCIAL", url_tmpl: "https://www.reddit.com/user/{u}/about.json",         check: reddit_check,     link: reddit_link    },
    PlatformDef { name: "PyPI",      cat: "CODE",   url_tmpl: "https://pypi.org/user/{u}/",                        check: always_found,     link: pypi_link      },
    PlatformDef { name: "Crates.io", cat: "CODE",   url_tmpl: "https://crates.io/api/v1/users/{u}",                check: cargo_check,      link: cargo_link     },
    PlatformDef { name: "Twitter",   cat: "SOCIAL", url_tmpl: "https://api.twitter.com/2/users/by/username/{u}",   check: twitter_check,    link: twitter_link   },
    PlatformDef { name: "Keybase",   cat: "CRYPTO", url_tmpl: "https://keybase.io/_/api/1.0/user/lookup.json?username={u}", check: keybase_check, link: keybase_link },
    PlatformDef { name: "HackerOne", cat: "SECURITY", url_tmpl: "https://api.hackerone.com/v1/users/{u}",          check: hackerone_check,  link: hackerone_link },
    PlatformDef { name: "Docker Hub",cat: "CODE",   url_tmpl: "https://hub.docker.com/v2/users/{u}/",              check: dockerhub_check,  link: dockerhub_link },
    PlatformDef { name: "SourceHut", cat: "CODE",   url_tmpl: "https://meta.sr.ht/api/user/{u}",                   check: sr_ht_check,      link: sr_ht_link     },
];

/// Evaluate a raw JSON response for one platform. Returns `Found`, `NotFound` or `Unverified`.
pub fn evaluate(def: &PlatformDef, username: &str, http_status: u16, body: &Value) -> PlatformResult {
    if http_status == 404 {
        return PlatformResult::not_found(def.name, def.cat);
    }
    if http_status == 429 {
        return PlatformResult::unverified(def.name, def.cat, None, Some("rate_limited".into()));
    }
    if http_status >= 500 {
        return PlatformResult::unverified(def.name, def.cat, None, Some(format!("http_{http_status}")));
    }
    if http_status == 200 || http_status == 0 {
        if (def.check)(body) {
            let url = safe_url((def.link)(username, body));
            PlatformResult {
                name: def.name.into(),
                cat: def.cat.into(),
                status: Status::Found,
                url,
                reason: None,
            }
        } else {
            PlatformResult::not_found(def.name, def.cat)
        }
    } else {
        PlatformResult::unverified(def.name, def.cat, None, Some(format!("http_{http_status}")))
    }
}
