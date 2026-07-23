use anyhow::Result;
use reqwest::Client;
use std::time::Duration;

use super::{CheckResult, Severity};
use crate::spec::Endpoint;

const BURST_COUNT: usize = 20;

/// Fires a quick burst of requests at each endpoint and checks whether
/// the API ever responds with 429 (rate limited).
pub async fn run(
    client: &Client,
    target: &str,
    endpoints: &[Endpoint],
) -> Result<Vec<CheckResult>> {
    let mut results = Vec::new();

    for ep in endpoints {
        let url = format!("{}{}", target.trim_end_matches('/'), ep.path);
        let mut saw_429 = false;

        for _ in 0..BURST_COUNT {
            let resp = client
                .request(ep.method.parse().unwrap_or(reqwest::Method::GET), &url)
                .send()
                .await;

            if let Ok(r) = resp {
                if r.status().as_u16() == 429 {
                    saw_429 = true;
                    break;
                }
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }

        if !saw_429 {
            results.push(CheckResult {
                endpoint: ep.path.clone(),
                method: ep.method.clone(),
                check_name: "missing_rate_limit".into(),
                severity: Severity::Low,
                finding: format!(
                    "No 429 seen after {} rapid requests — rate limiting may be absent",
                    BURST_COUNT
                ),
            });
        }
    }

    Ok(results)
}
