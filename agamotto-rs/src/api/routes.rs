use axum::{
    extract::WebSocketUpgrade,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use tower_http::cors::CorsLayer;

use crate::api::ws;

pub fn build_router() -> Router {
    Router::new()
        .route("/", get(index_handler))
        .route("/health", get(health_handler))
        .route("/api/health", get(health_handler))
        .route("/ws/username", get(ws_username))
        .route("/ws/email", get(ws_email))
        .route("/ws/domain", get(ws_domain))
        .route("/ws/image", get(ws_image))
        .route("/ws/phone", get(ws_phone))
        .route("/api/username", post(api_username))
        .layer(CorsLayer::permissive())
}

async fn index_handler() -> impl IntoResponse {
    let path = std::path::Path::new("static/index.html");
    match std::fs::read_to_string(path) {
        Ok(html) => Html(html).into_response(),
        Err(_) => Html("<h1>AGAMOTTO</h1><p>static/index.html not found</p>".to_string()).into_response(),
    }
}

async fn health_handler() -> impl IntoResponse {
    Json(json!({ "status": "ok", "version": "1.0.0", "engine": "agamotto-rs" }))
}

async fn ws_username(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(ws::handle_username_ws)
}
async fn ws_email(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(ws::handle_email_ws)
}
async fn ws_domain(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(ws::handle_domain_ws)
}
async fn ws_image(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(ws::handle_image_ws)
}
async fn ws_phone(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(ws::handle_phone_ws)
}

async fn api_username(Json(params): Json<Value>) -> impl IntoResponse {
    use crate::modules::username;
    use crate::scanner::{AsyncScanner, ScannerConfig};

    let u = params["q"].as_str().unwrap_or("").trim().to_string();
    if u.is_empty() {
        return Json(json!({"error":"username required"}));
    }

    let config = ScannerConfig::default();
    let scanner = match AsyncScanner::new(config) {
        Ok(s) => s,
        Err(e) => return Json(json!({"error": e.to_string()})),
    };

    let nsfw = params["nsfw"].as_str().map(|v| v == "1").unwrap_or(false);
    match username::scan_username(&u, &scanner, None, nsfw, None).await {
        Ok(r) => Json(json!({
            "results": r.found.iter().map(|s| json!({
                "site": s.site_name, "url": s.url,
                "category": s.category, "status": s.status.to_string(), "time": s.response_time
            })).collect::<Vec<_>>(),
            "total": r.total_sites,
            "found": r.found.len(),
            "time": format!("{:.2}", r.scan_time),
        })),
        Err(e) => Json(json!({"error": e.to_string()})),
    }
}
