use agamotto_core::{cors::allowed_origin, rate};
use futures::future::join_all;
use http_body_util::BodyExt;
use hyper::StatusCode;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde_json::{json, Value};
use std::time::Duration;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

const TIMEOUT: Duration = Duration::from_secs(7);
const UNVERIFIED_CODES: &[u16] = &[403, 429, 503, 504, 520, 521, 522, 523, 524];

#[derive(Clone)]
struct Platform {
    name: &'static str,
    cat: &'static str,
    url_tpl: Option<&'static str>, // None = static unverified tile
    method: &'static str,
    unverified: bool,
    skip_char: Option<char>, // skip username containing this char
}

const PLATFORMS: &[Platform] = &[
    // CODE
    Platform {
        name: "GitHub",
        cat: "CODE",
        url_tpl: Some("https://api.github.com/users/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "GitLab",
        cat: "CODE",
        url_tpl: Some("https://gitlab.com/api/v4/users?username={u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Bitbucket",
        cat: "CODE",
        url_tpl: Some("https://api.bitbucket.org/2.0/users/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Gitea.com",
        cat: "CODE",
        url_tpl: Some("https://gitea.com/api/v1/users/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Codeberg",
        cat: "CODE",
        url_tpl: Some("https://codeberg.org/api/v1/users/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "HackerNews",
        cat: "CODE",
        url_tpl: Some("https://hacker-news.firebaseio.com/v0/user/{u}.json"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Dev.to",
        cat: "CODE",
        url_tpl: Some("https://dev.to/api/users/by_username?url={u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "DockerHub",
        cat: "CODE",
        url_tpl: Some("https://hub.docker.com/v2/users/{u}/"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Codewars",
        cat: "CODE",
        url_tpl: Some("https://www.codewars.com/api/v1/users/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Codeforces",
        cat: "CODE",
        url_tpl: Some("https://codeforces.com/api/user.info?handles={u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Replit",
        cat: "CODE",
        url_tpl: Some("https://replit.com/data/profiles/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "SourceHut",
        cat: "CODE",
        url_tpl: Some("https://meta.sr.ht/api/user/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "NPM",
        cat: "CODE",
        url_tpl: Some("https://registry.npmjs.org/-/user/org.couchdb.user:{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "RubyGems",
        cat: "CODE",
        url_tpl: Some("https://rubygems.org/api/v1/profiles/{u}.json"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Hex.pm",
        cat: "CODE",
        url_tpl: Some("https://hex.pm/api/users/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "HuggingFace",
        cat: "CODE",
        url_tpl: Some("https://huggingface.co/api/users/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Scratch",
        cat: "CODE",
        url_tpl: Some("https://api.scratch.mit.edu/users/{u}/"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Lobsters",
        cat: "CODE",
        url_tpl: Some("https://lobste.rs/u/{u}.json"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Hashnode",
        cat: "CODE",
        url_tpl: Some("https://gql.hashnode.com/"),
        method: "POST",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "WordPress.com",
        cat: "BLOGGING",
        url_tpl: Some("https://public-api.wordpress.com/rest/v1.1/users/{u}/"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    // SOCIAL
    Platform {
        name: "Reddit",
        cat: "SOCIAL",
        url_tpl: Some("https://www.reddit.com/user/{u}/about.json"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Keybase",
        cat: "SOCIAL",
        url_tpl: Some("https://keybase.io/_/api/1.0/user/lookup.json?username={u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Gravatar",
        cat: "SOCIAL",
        url_tpl: Some("https://en.gravatar.com/{u}.json"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Imgur",
        cat: "SOCIAL",
        url_tpl: Some("https://api.imgur.com/3/account/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Bluesky",
        cat: "SOCIAL",
        url_tpl: Some(
            "https://bsky.social/xrpc/com.atproto.identity.resolveHandle?handle={u}.bsky.social",
        ),
        method: "GET",
        unverified: false,
        skip_char: Some('_'),
    },
    Platform {
        name: "Mastodon",
        cat: "SOCIAL",
        url_tpl: Some("https://mastodon.social/api/v1/accounts/lookup?acct={u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Lemmy",
        cat: "SOCIAL",
        url_tpl: Some("https://lemmy.world/api/v3/user?username={u}&limit=1"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Wikipedia",
        cat: "KNOWLEDGE",
        url_tpl: Some(
            "https://en.wikipedia.org/w/api.php?action=query&list=users&ususers={u}&format=json",
        ),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Discogs",
        cat: "MUSIC",
        url_tpl: Some("https://api.discogs.com/users/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Mixcloud",
        cat: "MUSIC",
        url_tpl: Some("https://api.mixcloud.com/{u}/"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Lichess",
        cat: "GAMING",
        url_tpl: Some("https://lichess.org/api/user/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Chess.com",
        cat: "GAMING",
        url_tpl: Some("https://api.chess.com/pub/player/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Roblox",
        cat: "GAMING",
        url_tpl: Some("https://users.roblox.com/v1/usernames/users"),
        method: "POST",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Minecraft",
        cat: "GAMING",
        url_tpl: Some("https://api.mojang.com/users/profiles/minecraft/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Speedrun.com",
        cat: "GAMING",
        url_tpl: Some("https://www.speedrun.com/api/v1/users?name={u}&max=1"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Duolingo",
        cat: "EDUCATION",
        url_tpl: Some("https://www.duolingo.com/2017-06-30/users?username={u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "TryHackMe",
        cat: "SECURITY",
        url_tpl: Some("https://tryhackme.com/api/user/exist/{u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "StackOverflow",
        cat: "DEV",
        url_tpl: Some(
            "https://api.stackexchange.com/2.3/users?inname={u}&site=stackoverflow&pagesize=5",
        ),
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "AskUbuntu",
        cat: "DEV",
        url_tpl: Some(
            "https://api.stackexchange.com/2.3/users?inname={u}&site=askubuntu&pagesize=5",
        ),
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "SuperUser",
        cat: "DEV",
        url_tpl: Some(
            "https://api.stackexchange.com/2.3/users?inname={u}&site=superuser&pagesize=5",
        ),
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "ServerFault",
        cat: "DEV",
        url_tpl: Some(
            "https://api.stackexchange.com/2.3/users?inname={u}&site=serverfault&pagesize=5",
        ),
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "MathSE",
        cat: "DEV",
        url_tpl: Some("https://api.stackexchange.com/2.3/users?inname={u}&site=math&pagesize=5"),
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "PhysicsSE",
        cat: "DEV",
        url_tpl: Some("https://api.stackexchange.com/2.3/users?inname={u}&site=physics&pagesize=5"),
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "Unix & Linux",
        cat: "DEV",
        url_tpl: Some("https://api.stackexchange.com/2.3/users?inname={u}&site=unix&pagesize=5"),
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "AniList",
        cat: "ANIME",
        url_tpl: Some("https://graphql.anilist.co"),
        method: "POST",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Kitsu",
        cat: "ANIME",
        url_tpl: Some("https://kitsu.app/api/edge/users?filter[name]={u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Fosstodon",
        cat: "SOCIAL",
        url_tpl: Some("https://fosstodon.org/api/v1/accounts/lookup?acct={u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Infosec.exchange",
        cat: "SECURITY",
        url_tpl: Some("https://infosec.exchange/api/v1/accounts/lookup?acct={u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Hachyderm",
        cat: "SOCIAL",
        url_tpl: Some("https://hachyderm.io/api/v1/accounts/lookup?acct={u}"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    Platform {
        name: "Open Collective",
        cat: "CODE",
        url_tpl: Some("https://opencollective.com/{u}/json"),
        method: "GET",
        unverified: false,
        skip_char: None,
    },
    // Static social tiles (login required, always unverified)
    Platform {
        name: "Instagram",
        cat: "SOCIAL",
        url_tpl: None,
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "X (Twitter)",
        cat: "SOCIAL",
        url_tpl: None,
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "Facebook",
        cat: "SOCIAL",
        url_tpl: None,
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "LinkedIn",
        cat: "SOCIAL",
        url_tpl: None,
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "TikTok",
        cat: "SOCIAL",
        url_tpl: None,
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "Snapchat",
        cat: "SOCIAL",
        url_tpl: None,
        method: "GET",
        unverified: true,
        skip_char: None,
    },
    Platform {
        name: "Threads",
        cat: "SOCIAL",
        url_tpl: None,
        method: "GET",
        unverified: true,
        skip_char: None,
    },
];

fn static_url(name: &str, username: &str) -> Option<String> {
    match name {
        "Instagram" => Some(format!("https://instagram.com/{username}")),
        "X (Twitter)" => Some(format!("https://x.com/{username}")),
        "Facebook" => Some(format!("https://facebook.com/{username}")),
        "LinkedIn" => Some(format!("https://linkedin.com/in/{username}")),
        "TikTok" => Some(format!("https://tiktok.com/@{username}")),
        "Snapchat" => Some(format!("https://snapchat.com/add/{username}")),
        "Threads" => Some(format!("https://threads.net/@{username}")),
        _ => None,
    }
}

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

    let uval = body
        .get("username")
        .or_else(|| body.get("u"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim_start_matches('@').trim().to_string());
    let username = match uval {
        Some(s) if !s.is_empty() && agamotto_core::validate::is_valid_username(&s) => s,
        _ => {
            return build_resp(
                StatusCode::BAD_REQUEST,
                json!({"error":"Invalid username"}),
                &origin,
            )
        }
    };

    let results = scan_all(&username).await;
    build_resp(StatusCode::OK, json!({"results": results}), &origin)
}

async fn scan_all(username: &str) -> Vec<Value> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; OSINT/1.0)")
        .redirect(reqwest::redirect::Policy::limited(5))
        .timeout(TIMEOUT)
        .build()
        .unwrap_or_default();

    let eu = utf8_percent_encode(username, NON_ALPHANUMERIC).to_string();

    // Split platforms into scannable vs static
    let mut normal_futs = Vec::new();
    let mut static_results = Vec::new();

    for p in PLATFORMS {
        if p.url_tpl.is_none() {
            static_results.push(json!({
                "name": p.name, "cat": p.cat,
                "url": static_url(p.name, username),
                "status": "unverified",
                "reason": "login required"
            }));
        } else {
            normal_futs.push(scan_one(&client, p, username, &eu));
        }
    }

    let mut normal: Vec<Value> = join_all(normal_futs).await;

    // Special platforms (TikTok, Steam, Telegram, YouTube, Twitch, Instagram)
    let special = scan_special(&client, username, &eu).await;
    let special_names: std::collections::HashSet<&str> = special
        .iter()
        .filter_map(|r| r.get("name").and_then(|v| v.as_str()))
        .collect();

    // Filter static results for platforms already in special
    static_results.retain(|r| {
        r.get("name")
            .and_then(|v| v.as_str())
            .map(|n| !special_names.contains(n))
            .unwrap_or(true)
    });

    normal.extend(static_results);
    normal.extend(special);
    normal
}

async fn scan_one(client: &reqwest::Client, p: &Platform, username: &str, eu: &str) -> Value {
    // Skip for platforms with character constraints
    if let Some(skip) = p.skip_char {
        if username.contains(skip) {
            return json!({
                "name": p.name, "cat": p.cat, "url": null,
                "status": "not_found",
                "reason": "username format not supported on this platform"
            });
        }
    }

    if p.name == "Imgur"
        && std::env::var("IMGUR_CLIENT_ID")
            .unwrap_or_default()
            .is_empty()
    {
        return json!({
            "name": p.name, "cat": p.cat,
            "url": format!("https://imgur.com/user/{username}"),
            "status": "unverified",
            "reason": "open to check"
        });
    }

    let url_tpl = match p.url_tpl {
        Some(u) => u,
        None => {
            return json!({"name": p.name, "cat": p.cat, "url": null, "status": "unverified", "reason": "login required"})
        }
    };

    let url = url_tpl.replace("{u}", eu);

    let resp = match build_request(client, p, &url, username).await {
        Ok(r) => r,
        Err(e) => {
            let reason = if e.to_string().to_lowercase().contains("timeout") {
                "timeout"
            } else if e.to_string().to_lowercase().contains("connect") {
                "connection error"
            } else {
                "network error"
            };
            return json!({"name": p.name, "cat": p.cat, "url": null, "status": "unverified", "reason": reason});
        }
    };

    let sc = resp.status().as_u16();

    if UNVERIFIED_CODES.contains(&sc) {
        let reason = unverified_reason(sc);
        return json!({"name": p.name, "cat": p.cat, "url": null, "status": "unverified", "reason": reason});
    }

    if sc == 404 {
        return json!({"name": p.name, "cat": p.cat, "url": null, "status": "not_found", "reason": null});
    }

    if sc == 400 {
        if let Ok(text) = resp.text().await {
            let lower = text.to_lowercase();
            if lower.contains("not found")
                || lower.contains("failed")
                || lower.contains("unable to resolve handle")
                || lower.contains("invalid handle")
            {
                return json!({"name": p.name, "cat": p.cat, "url": null, "status": "not_found", "reason": null});
            }
        }
        return json!({"name": p.name, "cat": p.cat, "url": null, "status": "unverified", "reason": format!("http {sc}")});
    }

    if (200..300).contains(&sc) {
        let data: Value = resp.json().await.unwrap_or(Value::Null);
        let (found, profile_url) = check_found(p, &data, username);
        if found {
            let status = if p.unverified { "unverified" } else { "found" };
            return json!({"name": p.name, "cat": p.cat, "url": profile_url, "status": status, "reason": null});
        }
        return json!({"name": p.name, "cat": p.cat, "url": null, "status": "not_found", "reason": null});
    }

    json!({"name": p.name, "cat": p.cat, "url": null, "status": "unverified", "reason": format!("http {sc}")})
}

async fn build_request(
    client: &reqwest::Client,
    p: &Platform,
    url: &str,
    username: &str,
) -> Result<reqwest::Response, reqwest::Error> {
    let req = match p.method {
        "POST" => {
            let body = build_post_body(p.name, username);
            client
                .post(url)
                .header("Content-Type", "application/json")
                .body(body)
        }
        _ => {
            let mut r = client.get(url);
            if p.name == "Reddit" {
                r = r.header("Accept", "application/json");
            }
            if p.name == "Imgur" {
                let imgur_id = std::env::var("IMGUR_CLIENT_ID").unwrap_or_default();
                r = r.header("Authorization", format!("Client-ID {imgur_id}"));
            }
            r
        }
    };
    req.send().await
}

fn build_post_body(name: &str, username: &str) -> String {
    match name {
        "Hashnode" => json!({
            "query": "query ($username: String!) { user(username: $username) { username } }",
            "variables": {"username": username}
        })
        .to_string(),
        "AniList" => json!({
            "query": "query ($name: String) { User(name: $name) { id name } }",
            "variables": {"name": username}
        })
        .to_string(),
        "Roblox" => json!({
            "usernames": [username],
            "excludeBannedUsers": true
        })
        .to_string(),
        _ => "{}".to_string(),
    }
}

fn check_found(p: &Platform, d: &Value, username: &str) -> (bool, Option<String>) {
    let u = username.to_lowercase();
    match p.name {
        "GitHub" | "Gitea.com" | "Codeberg" => {
            let login = d
                .get("login")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if !login.is_empty() && login == u {
                let url = d
                    .get("html_url")
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
                (true, url)
            } else {
                (false, None)
            }
        }
        "GitLab" => {
            if let Some(arr) = d.as_array() {
                for item in arr {
                    if item
                        .get("username")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_lowercase()
                        == u
                    {
                        let url = item
                            .get("web_url")
                            .and_then(|v| v.as_str())
                            .map(str::to_string);
                        return (true, url);
                    }
                }
            }
            (false, None)
        }
        "Bitbucket" => {
            let found = d.get("account_id").is_some() && d.get("error").is_none();
            let url = d
                .get("links")
                .and_then(|l| l.get("html"))
                .and_then(|h| h.get("href"))
                .and_then(|v| v.as_str())
                .map(str::to_string);
            (found, url)
        }
        "HackerNews" => {
            let id = d
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if !id.is_empty() && id == u {
                (
                    true,
                    Some(format!(
                        "https://news.ycombinator.com/user?id={}",
                        d.get("id").and_then(|v| v.as_str()).unwrap_or("")
                    )),
                )
            } else {
                (false, None)
            }
        }
        "Dev.to" => {
            let uname = d
                .get("username")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if uname == u {
                (true, Some(format!("https://dev.to/{uname}")))
            } else {
                (false, None)
            }
        }
        "DockerHub" | "Codewars" | "Hex.pm" => {
            let uname = d
                .get("username")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if uname == u {
                let url = match p.name {
                    "DockerHub" => Some(format!("https://hub.docker.com/u/{uname}")),
                    "Codewars" => Some(format!("https://www.codewars.com/users/{uname}")),
                    "Hex.pm" => Some(format!("https://hex.pm/users/{uname}")),
                    _ => None,
                };
                (true, url)
            } else {
                (false, None)
            }
        }
        "Codeforces" => {
            let ok = d.get("status").and_then(|v| v.as_str()) == Some("OK");
            if ok {
                if let Some(result) = d
                    .get("result")
                    .and_then(|v| v.as_array())
                    .and_then(|a| a.first())
                {
                    let handle = result
                        .get("handle")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_lowercase();
                    if handle == u {
                        return (
                            true,
                            Some(format!("https://codeforces.com/profile/{handle}")),
                        );
                    }
                }
            }
            (false, None)
        }
        "Replit" => {
            let uname = d
                .get("username")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if uname == u {
                (true, Some(format!("https://replit.com/@{uname}")))
            } else {
                (false, None)
            }
        }
        "SourceHut" => {
            let name = d.get("name").and_then(|v| v.as_str()).unwrap_or("");
            if !name.is_empty() {
                (true, Some(format!("https://sr.ht/~{name}")))
            } else {
                (false, None)
            }
        }
        "NPM" => {
            let name = d
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if name == u {
                (true, Some(format!("https://www.npmjs.com/~{name}")))
            } else {
                (false, None)
            }
        }
        "RubyGems" => {
            let handle = d
                .get("handle")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if handle == u {
                (
                    true,
                    Some(format!("https://rubygems.org/profiles/{handle}")),
                )
            } else {
                (false, None)
            }
        }
        "HuggingFace" => {
            let name = d
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if name == u {
                (true, Some(format!("https://huggingface.co/{}", username)))
            } else {
                (false, None)
            }
        }
        "Scratch" => {
            let uname = d
                .get("username")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if uname == u {
                (true, Some(format!("https://scratch.mit.edu/users/{uname}")))
            } else {
                (false, None)
            }
        }
        "Lobsters" => {
            let uname = d
                .get("username")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if uname == u {
                (true, Some(format!("https://lobste.rs/u/{uname}")))
            } else {
                (false, None)
            }
        }
        "Hashnode" => {
            let uname = d
                .pointer("/data/user/username")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !uname.is_empty() {
                (true, Some(format!("https://hashnode.com/@{uname}")))
            } else {
                (false, None)
            }
        }
        "WordPress.com" => {
            let login = d
                .get("login")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if d.get("ID").is_some() && login == u {
                let url = d
                    .get("profile_URL")
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
                (true, url)
            } else {
                (false, None)
            }
        }
        "Reddit" => {
            let name = d
                .pointer("/data/name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if name == u {
                (true, Some(format!("https://reddit.com/u/{}", username)))
            } else {
                (false, None)
            }
        }
        "Keybase" => {
            let (found, url) = keybase_check(d, &u);
            (found, url)
        }
        "Gravatar" => {
            let found = d
                .get("entry")
                .and_then(|e| e.as_array())
                .map(|a| !a.is_empty())
                .unwrap_or(false);
            if found {
                let url = d
                    .pointer("/entry/0/profileUrl")
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
                (true, url)
            } else {
                (false, None)
            }
        }
        "Imgur" => {
            let url_name = d
                .pointer("/data/url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if url_name == u {
                (true, Some(format!("https://imgur.com/user/{url_name}")))
            } else {
                (false, None)
            }
        }
        "Bluesky" => {
            let found = d.get("did").is_some();
            if found {
                (
                    true,
                    Some(format!("https://bsky.app/profile/{}.bsky.social", username)),
                )
            } else {
                (false, None)
            }
        }
        "Mastodon" | "Fosstodon" | "Infosec.exchange" | "Hachyderm" => {
            let uname = d
                .get("username")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if d.get("id").is_some() && uname == u {
                let url = d.get("url").and_then(|v| v.as_str()).map(str::to_string);
                (true, url)
            } else {
                (false, None)
            }
        }
        "Lemmy" => {
            let name = d
                .pointer("/person_view/person/name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if name == u {
                let url = d
                    .pointer("/person_view/person/actor_id")
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
                (true, url)
            } else {
                (false, None)
            }
        }
        "Wikipedia" => {
            let user = d.pointer("/query/users/0").unwrap_or(&Value::Null);
            let found = user.get("userid").is_some()
                && user.get("missing").is_none()
                && user.get("invalid").is_none();
            if found {
                (
                    true,
                    Some(format!("https://en.wikipedia.org/wiki/User:{}", username)),
                )
            } else {
                (false, None)
            }
        }
        "Discogs" => {
            let uname = d
                .get("username")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if uname == u {
                (true, Some(format!("https://www.discogs.com/user/{uname}")))
            } else {
                (false, None)
            }
        }
        "Mixcloud" => {
            let uname = d
                .get("username")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if uname == u {
                let url = d.get("url").and_then(|v| v.as_str()).map(str::to_string);
                (true, url)
            } else {
                (false, None)
            }
        }
        "Lichess" => {
            let id = d
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if id == u {
                (true, Some(format!("https://lichess.org/@/{id}")))
            } else {
                (false, None)
            }
        }
        "Chess.com" => {
            let uname = d
                .get("username")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if uname == u {
                let url = d.get("url").and_then(|v| v.as_str()).map(str::to_string);
                (true, url)
            } else {
                (false, None)
            }
        }
        "Roblox" => {
            if let Some(arr) = d.get("data").and_then(|v| v.as_array()) {
                for item in arr {
                    if item
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_lowercase()
                        == u
                    {
                        let id = item.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                        return (
                            true,
                            Some(format!("https://www.roblox.com/users/{id}/profile")),
                        );
                    }
                }
            }
            (false, None)
        }
        "Minecraft" => {
            let name = d
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if d.get("id").is_some() && name == u {
                (
                    true,
                    Some(format!("https://namemc.com/profile/{}", username)),
                )
            } else {
                (false, None)
            }
        }
        "Speedrun.com" => {
            if let Some(arr) = d.get("data").and_then(|v| v.as_array()) {
                for item in arr {
                    let iname = item
                        .pointer("/names/international")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_lowercase();
                    if iname == u {
                        let url = item
                            .get("weblink")
                            .and_then(|v| v.as_str())
                            .map(str::to_string);
                        return (true, url);
                    }
                }
            }
            (false, None)
        }
        "Duolingo" => {
            if let Some(arr) = d.get("users").and_then(|v| v.as_array()) {
                for user in arr {
                    if user
                        .get("username")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_lowercase()
                        == u
                    {
                        let uname = user.get("username").and_then(|v| v.as_str()).unwrap_or("");
                        return (
                            true,
                            Some(format!("https://www.duolingo.com/profile/{uname}")),
                        );
                    }
                }
            }
            (false, None)
        }
        "TryHackMe" => (
            d.get("exists").and_then(|v| v.as_bool()) == Some(true),
            Some(format!("https://tryhackme.com/p/{}", username)),
        ),
        "StackOverflow" | "AskUbuntu" | "SuperUser" | "ServerFault" | "MathSE" | "PhysicsSE"
        | "Unix & Linux" => {
            if let Some(items) = d.get("items").and_then(|v| v.as_array()) {
                for item in items {
                    if item
                        .get("display_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_lowercase()
                        == u
                    {
                        let url = item
                            .get("link")
                            .and_then(|v| v.as_str())
                            .map(str::to_string);
                        return (true, url);
                    }
                }
            }
            (false, None)
        }
        "AniList" => {
            let name = d
                .pointer("/data/User/name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            if name == u {
                let display = d
                    .pointer("/data/User/name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                (true, Some(format!("https://anilist.co/user/{display}")))
            } else {
                (false, None)
            }
        }
        "Kitsu" => {
            if let Some(arr) = d.get("data").and_then(|v| v.as_array()) {
                for item in arr {
                    if item
                        .pointer("/attributes/name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_lowercase()
                        == u
                    {
                        let name = item
                            .pointer("/attributes/name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        return (true, Some(format!("https://kitsu.app/users/{name}")));
                    }
                }
            }
            (false, None)
        }
        "Open Collective" => {
            let found = d.get("slug").or_else(|| d.get("name")).is_some();
            if found {
                (
                    true,
                    Some(format!("https://opencollective.com/{}", username)),
                )
            } else {
                (false, None)
            }
        }
        _ => (false, None),
    }
}

fn keybase_check(d: &Value, u: &str) -> (bool, Option<String>) {
    let them = match d.get("them") {
        Some(t) => t,
        None => return (false, None),
    };
    let uname = if let Some(obj) = them.as_object() {
        obj.get("basics")
            .and_then(|b| b.get("username"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
    } else if let Some(arr) = them.as_array() {
        arr.first()
            .and_then(|e| e.get("basics"))
            .and_then(|b| b.get("username"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
    } else {
        ""
    };
    if !uname.is_empty() && uname.to_lowercase() == *u {
        (true, Some(format!("https://keybase.io/{uname}")))
    } else {
        (false, None)
    }
}

async fn scan_special(client: &reqwest::Client, username: &str, eu: &str) -> Vec<Value> {
    let mut results = Vec::new();

    // TikTok via oEmbed
    let tiktok_url = format!("https://www.tiktok.com/oembed?url=https://www.tiktok.com/%40{eu}");
    match client.get(&tiktok_url).send().await {
        Ok(r) => {
            let sc = r.status().as_u16();
            if sc == 200 {
                let d: Value = r.json().await.unwrap_or(Value::Null);
                if d.get("embed_product_id").is_some() || d.get("author_name").is_some() {
                    results.push(json!({"name":"TikTok","cat":"SOCIAL","url":format!("https://tiktok.com/@{username}"),"status":"found","reason":null}));
                } else {
                    results.push(json!({"name":"TikTok","cat":"SOCIAL","url":null,"status":"not_found","reason":null}));
                }
            } else if sc == 404 {
                results.push(json!({"name":"TikTok","cat":"SOCIAL","url":null,"status":"not_found","reason":null}));
            } else {
                results.push(json!({"name":"TikTok","cat":"SOCIAL","url":null,"status":"unverified","reason":format!("http {sc}")}));
            }
        }
        Err(_) => results.push(json!({"name":"TikTok","cat":"SOCIAL","url":null,"status":"unverified","reason":"timeout"})),
    }

    // Steam via XML
    let steam_url = format!("https://steamcommunity.com/id/{eu}?xml=1");
    match client.get(&steam_url).header("Accept", "application/xml, text/xml, */*").send().await {
        Ok(r) => {
            let sc = r.status().as_u16();
            if sc == 200 {
                let text = r.text().await.unwrap_or_default();
                if text.contains("<steamID64>") && !text[..200.min(text.len())].contains("<error>") {
                    results.push(json!({"name":"Steam","cat":"GAMING","url":format!("https://steamcommunity.com/id/{username}"),"status":"found","reason":null}));
                } else {
                    results.push(json!({"name":"Steam","cat":"GAMING","url":null,"status":"not_found","reason":null}));
                }
            } else if sc == 404 {
                results.push(json!({"name":"Steam","cat":"GAMING","url":null,"status":"not_found","reason":null}));
            } else {
                results.push(json!({"name":"Steam","cat":"GAMING","url":null,"status":"unverified","reason":format!("http {sc}")}));
            }
        }
        Err(_) => results.push(json!({"name":"Steam","cat":"GAMING","url":null,"status":"unverified","reason":"timeout"})),
    }

    // Telegram via page scrape
    let tg_url = format!("https://t.me/{eu}");
    match client.get(&tg_url).header("Accept-Language", "en-US").header("User-Agent", "curl/7.88").send().await {
        Ok(r) => {
            let sc = r.status().as_u16();
            if sc == 200 {
                let text = r.text().await.unwrap_or_default();
                // Extract og:title
                let title = extract_og_title(&text);
                let generic = format!("contact @{}", username.to_lowercase());
                if !title.is_empty() && title.to_lowercase() != generic && !title.to_lowercase().contains("telegram") {
                    results.push(json!({"name":"Telegram","cat":"SOCIAL","url":tg_url,"status":"found","reason":null}));
                } else {
                    results.push(json!({"name":"Telegram","cat":"SOCIAL","url":tg_url,"status":"unverified","reason":"generic page — cannot confirm without login"}));
                }
            } else {
                results.push(json!({"name":"Telegram","cat":"SOCIAL","url":null,"status":"not_found","reason":null}));
            }
        }
        Err(_) => results.push(json!({"name":"Telegram","cat":"SOCIAL","url":null,"status":"unverified","reason":"timeout"})),
    }

    // YouTube (optional key)
    let yt_key = std::env::var("YOUTUBE_API_KEY").unwrap_or_default();
    if !yt_key.is_empty() {
        let yt_url = format!("https://www.googleapis.com/youtube/v3/channels?part=snippet&forHandle={eu}&key={yt_key}");
        match client.get(&yt_url).send().await {
            Ok(r) if r.status().as_u16() == 200 => {
                let d: Value = r.json().await.unwrap_or(Value::Null);
                if d.get("items").and_then(|v| v.as_array()).map(|a| !a.is_empty()).unwrap_or(false) {
                    results.push(json!({"name":"YouTube","cat":"SOCIAL","url":format!("https://youtube.com/@{username}"),"status":"found","reason":null}));
                } else {
                    results.push(json!({"name":"YouTube","cat":"SOCIAL","url":null,"status":"not_found","reason":null}));
                }
            }
            Ok(r) => results.push(json!({"name":"YouTube","cat":"SOCIAL","url":null,"status":"unverified","reason":format!("http {}", r.status().as_u16())})),
            Err(_) => results.push(json!({"name":"YouTube","cat":"SOCIAL","url":null,"status":"unverified","reason":"timeout"})),
        }
    }

    // Twitch (optional keys)
    let tw_id = std::env::var("TWITCH_CLIENT_ID").unwrap_or_default();
    let tw_secret = std::env::var("TWITCH_CLIENT_SECRET").unwrap_or_default();
    if !tw_id.is_empty() && !tw_secret.is_empty() {
        let token_params = [
            ("client_id", tw_id.as_str()),
            ("client_secret", tw_secret.as_str()),
            ("grant_type", "client_credentials"),
        ];
        if let Ok(token_resp) = client
            .post("https://id.twitch.tv/oauth2/token")
            .form(&token_params)
            .send()
            .await
        {
            if let Ok(td) = token_resp.json::<Value>().await {
                if let Some(token) = td.get("access_token").and_then(|v| v.as_str()) {
                    let users_url = format!("https://api.twitch.tv/helix/users?login={eu}");
                    match client.get(&users_url).header("Client-ID", &tw_id).header("Authorization", format!("Bearer {token}")).send().await {
                        Ok(r) if r.status().as_u16() == 200 => {
                            if let Ok(d) = r.json::<Value>().await {
                                let arr = d.get("data").and_then(|v| v.as_array()).cloned().unwrap_or_default();
                                if arr.first().and_then(|e| e.get("login")).and_then(|v| v.as_str()).unwrap_or("").to_lowercase() == username.to_lowercase() {
                                    let login = arr[0].get("login").and_then(|v| v.as_str()).unwrap_or(username);
                                    results.push(json!({"name":"Twitch","cat":"SOCIAL","url":format!("https://twitch.tv/{login}"),"status":"found","reason":null}));
                                } else {
                                    results.push(json!({"name":"Twitch","cat":"SOCIAL","url":null,"status":"not_found","reason":null}));
                                }
                            }
                        }
                        Ok(r) => results.push(json!({"name":"Twitch","cat":"SOCIAL","url":null,"status":"unverified","reason":format!("http {}", r.status().as_u16())})),
                        Err(_) => results.push(json!({"name":"Twitch","cat":"SOCIAL","url":null,"status":"unverified","reason":"error"})),
                    }
                }
            }
        }
    }

    results
}

fn extract_og_title(html: &str) -> String {
    let needle = r#"<meta property="og:title" content=""#;
    if let Some(start) = html.find(needle) {
        let rest = &html[start + needle.len()..];
        if let Some(end) = rest.find('"') {
            return rest[..end].trim().to_string();
        }
    }
    String::new()
}

fn unverified_reason(sc: u16) -> &'static str {
    match sc {
        403 | 401 => "login required",
        429 => "rate limited by site",
        503 => "service unavailable",
        504 => "gateway timeout",
        520 => "origin error",
        521 => "web server down",
        522 => "connection timed out",
        523 => "origin unreachable",
        524 => "timeout occurred",
        _ => "http error",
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

#[cfg(test)]
mod tests {
    use super::{scan_one, Platform};

    fn imgur_platform() -> Platform {
        Platform {
            name: "Imgur",
            cat: "SOCIAL",
            url_tpl: Some("https://api.imgur.com/3/account/{u}"),
            method: "GET",
            unverified: false,
            skip_char: None,
        }
    }

    #[tokio::test]
    async fn imgur_no_key_returns_unverified() {
        // Ensure IMGUR_CLIENT_ID is not set for this test
        std::env::remove_var("IMGUR_CLIENT_ID");
        let client = reqwest::Client::new();
        let p = imgur_platform();
        let result = scan_one(&client, &p, "testuser", "testuser").await;
        assert_eq!(result["status"], "unverified");
        assert_eq!(result["reason"], "open to check");
        assert!(result["url"]
            .as_str()
            .unwrap_or("")
            .contains("imgur.com/user/testuser"));
    }
}
