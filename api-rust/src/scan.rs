use std::time::Duration;
use futures::future::join_all;
use reqwest::Client;
use serde_json::Value;
use crate::platform::{PLATFORMS, evaluate};
use crate::types::PlatformResult;

const TIMEOUT_SECS: u64 = 5;
const CONCURRENCY: usize = 10;

pub async fn scan_username(username: &str, client: &Client) -> Vec<PlatformResult> {
    let chunks: Vec<_> = PLATFORMS.chunks(CONCURRENCY).collect();
    let mut results = Vec::new();

    for chunk in chunks {
        let futs: Vec<_> = chunk.iter().map(|def| {
            let url = def.url_tmpl.replace("{u}", &urlencoding::encode(username));
            async move {
                let res = tokio::time::timeout(
                    Duration::from_secs(TIMEOUT_SECS),
                    client.get(&url)
                        .header("User-Agent", "agamotto-osint/1.0")
                        .send()
                ).await;

                match res {
                    Ok(Ok(resp)) => {
                        let status = resp.status().as_u16();
                        let body: Value = resp.json().await.unwrap_or(Value::Null);
                        evaluate(def, username, status, &body)
                    }
                    Ok(Err(_)) | Err(_) => {
                        crate::types::PlatformResult::unverified(
                            def.name, def.cat, None, Some("timeout_or_error".into())
                        )
                    }
                }
            }
        }).collect();

        let chunk_results = join_all(futs).await;
        results.extend(chunk_results);
    }

    // Sort: found first, then unverified, then not_found
    results.sort_by_key(|r| match r.status {
        crate::types::Status::Found => 0,
        crate::types::Status::Unverified => 1,
        crate::types::Status::NotFound => 2,
    });

    results
}
