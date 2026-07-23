use anyhow::Result;
use reqwest::Client;

use super::{CheckResult, Severity};
use crate::spec::Endpoint;

const EXPECTED_HEADERS: &[&str] = &[
    "strict-transport-security",
    "x-content-type-options",
    "x-frame-options",
    "content-security-policy",
];

/// Checks each endpoint's response for common missing security headers.
pub async fn run(
    client: &Client,
    target: &str,
    endpoints: &[Endpoint],
) -> Result<Vec<CheckResult>> {
    let mut results = Vec::new();

    for ep in endpoints {
        let url = format!("{}{}", target.trim_end_matches('/'), ep.path);

        let resp = client
            .request(ep.method.parse().unwrap_or(reqwest::Method::GET), &url)
            .send()
            .await;

        if let Ok(r) = resp {
            let present: Vec<&str> = EXPECTED_HEADERS
                .iter()
                .filter(|h| r.headers().contains_key(**h))
                .copied()
                .collect();

            let missing: Vec<&str> = EXPECTED_HEADERS
                .iter()
                .filter(|h| !present.contains(h))
                .copied()
                .collect();

            if !missing.is_empty() {
                results.push(CheckResult {
                    endpoint: ep.path.clone(),
                    method: ep.method.clone(),
                    check_name: "missing_security_headers".into(),
                    severity: Severity::Medium,
                    finding: format!("Missing headers: {}", missing.join(", ")),
                });
            }
        }
    }

    Ok(results)
}
