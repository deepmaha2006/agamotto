use axum::extract::ws::{Message, WebSocket};
use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::mpsc;

use crate::models::{SiteResult, Status};
use crate::scanner::{AsyncScanner, ScannerConfig};

pub async fn handle_username_ws(socket: WebSocket) {
    let (mut tx, mut rx) = socket.split();

    // Receive params
    let params: Value = match rx.next().await {
        Some(Ok(Message::Text(t))) => serde_json::from_str(&t).unwrap_or(json!({})),
        _ => { let _ = tx.send(Message::Text(json!({"type":"error","message":"no params"}).to_string())).await; return; }
    };

    let username = params["username"].as_str().unwrap_or("").trim().to_string();
    if username.is_empty() {
        let _ = tx.send(Message::Text(json!({"type":"error","message":"username required"}).to_string())).await;
        return;
    }

    let categories: Option<Vec<String>> = params["categories"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| s.split(',').map(|c| c.trim().to_string()).collect());
    let nsfw = params["nsfw"].as_bool().unwrap_or(false);
    let timeout_secs = params["timeout"].as_u64().unwrap_or(10).min(30);
    let concurrent = params["concurrent"].as_u64().unwrap_or(50).min(100) as usize;

    let _ = tx.send(Message::Text(json!({
        "type": "start",
        "username": username,
        "message": format!("Scanning {}...", username)
    }).to_string())).await;

    let config = ScannerConfig {
        max_concurrent: concurrent,
        timeout_secs,
        proxy: None,
        delay_ms: 0,
    };
    let scanner = match AsyncScanner::new(config) {
        Ok(s) => Arc::new(s),
        Err(e) => {
            let _ = tx.send(Message::Text(json!({"type":"error","message": e.to_string()}).to_string())).await;
            return;
        }
    };

    let sites = match crate::modules::username::load_sites() {
        Ok(s) => s,
        Err(e) => {
            let _ = tx.send(Message::Text(json!({"type":"error","message": e.to_string()}).to_string())).await;
            return;
        }
    };

    let filtered = crate::modules::username::filter_sites(&sites, categories.as_deref(), nsfw, None);
    let tasks = crate::modules::username::build_tasks(&username, &filtered);
    let total = tasks.len();

    let _ = tx.send(Message::Text(json!({"type":"total","total":total}).to_string())).await;

    let (progress_tx, mut progress_rx) = mpsc::unbounded_channel::<SiteResult>();
    let scan_fut = {
        let scanner = scanner.clone();
        tokio::spawn(async move {
            scanner.scan_sites(tasks, Some(progress_tx)).await
        })
    };

    let start_time = std::time::Instant::now();
    let mut found_count = 0usize;
    let mut scanned = 0usize;

    while let Some(result) = progress_rx.recv().await {
        scanned += 1;
        let is_found = result.status == Status::Found;
        if is_found { found_count += 1; }

        let msg = json!({
            "type": "result",
            "site": result.site_name,
            "url": result.url,
            "status": result.status.to_string(),
            "category": result.category,
            "time": result.response_time,
            "scanned": scanned,
            "total": total,
        });
        if tx.send(Message::Text(msg.to_string())).await.is_err() { break; }
    }

    let _ = scan_fut.await;
    let elapsed = start_time.elapsed().as_secs_f64();

    let _ = tx.send(Message::Text(json!({
        "type": "done",
        "username": username,
        "found": found_count,
        "total": total,
        "time": format!("{:.2}", elapsed)
    }).to_string())).await;
}

pub async fn handle_email_ws(socket: WebSocket) {
    let (mut tx, mut rx) = socket.split();
    let params: Value = match rx.next().await {
        Some(Ok(Message::Text(t))) => serde_json::from_str(&t).unwrap_or(json!({})),
        _ => return,
    };

    let email = params["email"].as_str().unwrap_or("").trim().to_string();
    if email.is_empty() {
        let _ = tx.send(Message::Text(json!({"type":"error","message":"email required"}).to_string())).await;
        return;
    }

    let _ = tx.send(Message::Text(json!({"type":"start","message":format!("Investigating {}...", email)}).to_string())).await;

    let config = ScannerConfig::default();
    let scanner = match AsyncScanner::new(config) { Ok(s) => Arc::new(s), Err(_) => return };
    let client = scanner_client();

    match crate::modules::email::scan_email(&email, &scanner, &client).await {
        Ok(result) => {
            let _ = tx.send(Message::Text(json!({"type":"done","result":result}).to_string())).await;
        }
        Err(e) => {
            let _ = tx.send(Message::Text(json!({"type":"error","message": e.to_string()}).to_string())).await;
        }
    }
}

pub async fn handle_domain_ws(socket: WebSocket) {
    let (mut tx, mut rx) = socket.split();
    let params: Value = match rx.next().await {
        Some(Ok(Message::Text(t))) => serde_json::from_str(&t).unwrap_or(json!({})),
        _ => return,
    };

    let target = params["target"].as_str().unwrap_or("").trim().to_string();
    if target.is_empty() {
        let _ = tx.send(Message::Text(json!({"type":"error","message":"target required"}).to_string())).await;
        return;
    }

    let _ = tx.send(Message::Text(json!({"type":"start","message":format!("Investigating {}...", target)}).to_string())).await;
    let client = scanner_client();

    match crate::modules::domain::scan_domain(&target, &client).await {
        Ok(result) => {
            let _ = tx.send(Message::Text(json!({"type":"done","result":result}).to_string())).await;
        }
        Err(e) => {
            let _ = tx.send(Message::Text(json!({"type":"error","message": e.to_string()}).to_string())).await;
        }
    }
}

pub async fn handle_image_ws(socket: WebSocket) {
    let (mut tx, mut rx) = socket.split();
    let params: Value = match rx.next().await {
        Some(Ok(Message::Text(t))) => serde_json::from_str(&t).unwrap_or(json!({})),
        _ => return,
    };

    let _ = tx.send(Message::Text(json!({"type":"start","message":"Analyzing image..."}).to_string())).await;
    let client = scanner_client();

    match crate::modules::image::analyze_image(&params, &client).await {
        Ok(result) => {
            let _ = tx.send(Message::Text(json!({"type":"done","result":result}).to_string())).await;
        }
        Err(e) => {
            let _ = tx.send(Message::Text(json!({"type":"error","message": e.to_string()}).to_string())).await;
        }
    }
}

pub async fn handle_phone_ws(socket: WebSocket) {
    let (mut tx, mut rx) = socket.split();
    let params: Value = match rx.next().await {
        Some(Ok(Message::Text(t))) => serde_json::from_str(&t).unwrap_or(json!({})),
        _ => return,
    };

    let number = params["number"].as_str().unwrap_or("").trim().to_string();
    if number.is_empty() {
        let _ = tx.send(Message::Text(json!({"type":"error","message":"phone number required"}).to_string())).await;
        return;
    }

    // Strict E.164 validation
    let clean: String = number.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
    if !clean.starts_with('+') || clean.len() < 7 || clean.len() > 16 {
        let _ = tx.send(Message::Text(json!({"type":"error","message":"invalid E.164 format — must start with + and be 7-15 digits"}).to_string())).await;
        return;
    }

    let _ = tx.send(Message::Text(json!({"type":"start","message":format!("Investigating {}...", clean)}).to_string())).await;
    let client = scanner_client();

    match crate::modules::phone::scan_phone(&clean, &client).await {
        Ok(result) => {
            let _ = tx.send(Message::Text(json!({"type":"done","result":result}).to_string())).await;
        }
        Err(e) => {
            let _ = tx.send(Message::Text(json!({"type":"error","message": e.to_string()}).to_string())).await;
        }
    }
}

fn scanner_client() -> reqwest::Client {
    reqwest::ClientBuilder::new()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent("Mozilla/5.0 (NexusOSINT/2.0)")
        .danger_accept_invalid_certs(false)
        .build()
        .expect("failed to build HTTP client")
}
