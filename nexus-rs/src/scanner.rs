use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use reqwest::{Client, ClientBuilder, StatusCode};
use regex::Regex;
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;
use tokio::time::timeout;

use crate::models::{SiteResult, Status};

#[derive(Debug, Clone)]
pub struct ScanTask {
    pub site_name: String,
    pub url: String,
    pub url_probe: Option<String>,
    pub error_type: String,
    pub error_code: Option<u16>,
    pub error_msg: Option<String>,
    pub category: String,
    pub is_nsfw: bool,
    pub regex_check: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ScannerConfig {
    pub max_concurrent: usize,
    pub timeout_secs: u64,
    pub proxy: Option<String>,
    pub delay_ms: u64,
}

impl Default for ScannerConfig {
    fn default() -> Self {
        Self {
            max_concurrent: 50,
            timeout_secs: 10,
            proxy: None,
            delay_ms: 0,
        }
    }
}

pub struct AsyncScanner {
    client: Client,
    semaphore: Arc<Semaphore>,
    config: ScannerConfig,
}

impl AsyncScanner {
    pub fn new(config: ScannerConfig) -> Result<Self> {
        let mut builder = ClientBuilder::new()
            .timeout(Duration::from_secs(config.timeout_secs))
            .user_agent(Self::random_ua())
            .danger_accept_invalid_certs(false)
            .redirect(reqwest::redirect::Policy::limited(5))
            .tcp_keepalive(Duration::from_secs(30))
            .pool_max_idle_per_host(4);

        if let Some(ref proxy_url) = config.proxy {
            builder = builder.proxy(reqwest::Proxy::all(proxy_url)?);
        }

        let client = builder.build()?;
        let semaphore = Arc::new(Semaphore::new(config.max_concurrent));

        Ok(Self { client, semaphore, config })
    }

    fn random_ua() -> &'static str {
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
         (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"
    }

    pub async fn check_site(&self, task: ScanTask) -> SiteResult {
        let _permit = self.semaphore.acquire().await.unwrap();
        let probe_url = task.url_probe.as_deref().unwrap_or(&task.url).to_string();
        let check_url = task.url.clone();
        let start = Instant::now();

        if self.config.delay_ms > 0 {
            tokio::time::sleep(Duration::from_millis(self.config.delay_ms)).await;
        }

        let result = timeout(
            Duration::from_secs(self.config.timeout_secs + 2),
            self.client.get(&probe_url).send(),
        )
        .await;

        let elapsed = start.elapsed().as_secs_f64();

        match result {
            Err(_) | Ok(Err(_)) => SiteResult {
                site_name: task.site_name,
                url: check_url,
                status: Status::Error,
                category: task.category,
                response_time: elapsed,
                http_code: None,
                error: Some("timeout or connection error".to_string()),
                is_nsfw: task.is_nsfw,
            },
            Ok(Ok(resp)) => {
                let http_code = resp.status().as_u16();
                let status = self.evaluate_response(resp, &task, http_code).await;
                SiteResult {
                    site_name: task.site_name,
                    url: check_url,
                    status,
                    category: task.category,
                    response_time: elapsed,
                    http_code: Some(http_code),
                    error: None,
                    is_nsfw: task.is_nsfw,
                }
            }
        }
    }

    async fn evaluate_response(
        &self,
        resp: reqwest::Response,
        task: &ScanTask,
        code: u16,
    ) -> Status {
        match task.error_type.as_str() {
            "status_code" => {
                let not_found_code = task.error_code.unwrap_or(404);
                if code == not_found_code {
                    Status::NotFound
                } else if code < 400 {
                    if let Some(ref pattern) = task.regex_check {
                        if let Ok(re) = Regex::new(pattern) {
                            if let Ok(body) = resp.text().await {
                                if re.is_match(&body) {
                                    return Status::Found;
                                } else {
                                    return Status::NotFound;
                                }
                            }
                        }
                    }
                    Status::Found
                } else if code == 429 {
                    Status::RateLimited
                } else {
                    Status::Unknown
                }
            }
            "message" => {
                let error_msg = task.error_msg.as_deref().unwrap_or("not found");
                if let Ok(body) = resp.text().await {
                    if body.to_lowercase().contains(&error_msg.to_lowercase()) {
                        Status::NotFound
                    } else {
                        Status::Found
                    }
                } else {
                    Status::Unknown
                }
            }
            "response_url" => {
                let final_url = resp.url().to_string();
                if final_url.contains(task.error_msg.as_deref().unwrap_or("404"))
                    || final_url != task.url
                {
                    Status::NotFound
                } else {
                    Status::Found
                }
            }
            _ => {
                if code < 400 { Status::Found } else { Status::NotFound }
            }
        }
    }

    pub async fn scan_sites(
        &self,
        tasks: Vec<ScanTask>,
        progress_tx: Option<tokio::sync::mpsc::UnboundedSender<SiteResult>>,
    ) -> Vec<SiteResult> {
        let scanner = Arc::new(self);
        let mut handles = Vec::with_capacity(tasks.len());

        for task in tasks {
            let tx = progress_tx.clone();
            // We can't clone self directly since we don't own the Arc here.
            // Instead, borrow the client/semaphore directly.
            let client = scanner.client.clone();
            let sem = scanner.semaphore.clone();
            let cfg = scanner.config.clone();
            handles.push(tokio::spawn(async move {
                let _permit = sem.acquire_owned().await.unwrap();
                let probe_url = task.url_probe.as_deref().unwrap_or(&task.url).to_string();
                let check_url = task.url.clone();
                let start = Instant::now();

                if cfg.delay_ms > 0 {
                    tokio::time::sleep(Duration::from_millis(cfg.delay_ms)).await;
                }

                let result = timeout(
                    Duration::from_secs(cfg.timeout_secs + 2),
                    client.get(&probe_url).send(),
                )
                .await;

                let elapsed = start.elapsed().as_secs_f64();
                let site_result = match result {
                    Err(_) | Ok(Err(_)) => SiteResult {
                        site_name: task.site_name.clone(),
                        url: check_url,
                        status: Status::Error,
                        category: task.category.clone(),
                        response_time: elapsed,
                        http_code: None,
                        error: Some("timeout".to_string()),
                        is_nsfw: task.is_nsfw,
                    },
                    Ok(Ok(resp)) => {
                        let http_code = resp.status().as_u16();
                        let status = evaluate_response_static(resp, &task, http_code).await;
                        SiteResult {
                            site_name: task.site_name.clone(),
                            url: check_url,
                            status,
                            category: task.category.clone(),
                            response_time: elapsed,
                            http_code: Some(http_code),
                            error: None,
                            is_nsfw: task.is_nsfw,
                        }
                    }
                };

                if let Some(tx) = tx {
                    let _ = tx.send(site_result.clone());
                }
                site_result
            }));
        }

        let mut results = Vec::with_capacity(handles.len());
        for h in handles {
            if let Ok(r) = h.await {
                results.push(r);
            }
        }
        results
    }
}

async fn evaluate_response_static(
    resp: reqwest::Response,
    task: &ScanTask,
    code: u16,
) -> Status {
    match task.error_type.as_str() {
        "status_code" => {
            let not_found_code = task.error_code.unwrap_or(404);
            if code == not_found_code {
                Status::NotFound
            } else if code < 400 {
                if let Some(ref pattern) = task.regex_check {
                    if let Ok(re) = Regex::new(pattern) {
                        if let Ok(body) = resp.text().await {
                            return if re.is_match(&body) { Status::Found } else { Status::NotFound };
                        }
                    }
                }
                Status::Found
            } else if code == 429 {
                Status::RateLimited
            } else {
                Status::Unknown
            }
        }
        "message" => {
            let error_msg = task.error_msg.as_deref().unwrap_or("not found");
            if let Ok(body) = resp.text().await {
                if body.to_lowercase().contains(&error_msg.to_lowercase()) {
                    Status::NotFound
                } else {
                    Status::Found
                }
            } else {
                Status::Unknown
            }
        }
        _ => {
            if code < 400 { Status::Found } else { Status::NotFound }
        }
    }
}
