use clap::{Parser, Subcommand};
use serde_json::Value;
use std::time::Duration;

const BASE_URL: &str = "https://agamotto-osint.vercel.app";

#[derive(Parser)]
#[command(
    name = "agamotto",
    about = "OSINT lookups: email, domain, phone, username"
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Email { email: String },
    Domain { domain: String },
    Phone { number: String },
    Username { username: String },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .user_agent("agamotto-cli/1.0.0")
        .build()
        .expect("failed to build HTTP client");

    let result = match cli.command {
        Cmd::Email { email } => {
            post(&client, "/api/email", serde_json::json!({"email": email})).await
        }
        Cmd::Domain { domain } => {
            post(
                &client,
                "/api/domain",
                serde_json::json!({"domain": domain}),
            )
            .await
        }
        Cmd::Phone { number, .. } => {
            post(&client, "/api/phone", serde_json::json!({"phone": number})).await
        }
        Cmd::Username { username } => {
            post(
                &client,
                "/api/username",
                serde_json::json!({"username": username}),
            )
            .await
        }
    };

    match result {
        Ok(v) => println!(
            "{}",
            serde_json::to_string_pretty(&v).unwrap_or_else(|_| v.to_string())
        ),
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

async fn post(client: &reqwest::Client, path: &str, body: Value) -> Result<Value, String> {
    let url = format!("{BASE_URL}{path}");
    let resp = client
        .post(&url)
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = resp.status();
    let v: Value = resp.json().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        let msg = v
            .get("error")
            .and_then(|e| e.as_str())
            .unwrap_or("unknown error");
        return Err(format!("HTTP {status}: {msg}"));
    }
    Ok(v)
}
