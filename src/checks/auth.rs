use anyhow::Result;
use reqwest::Client;
use serde_json::Value;

use super::{CheckResult, Severity};
use crate::spec::{self, Endpoint};

pub async fn run(
    client: &Client,
    target: &str,
    endpoints: &[Endpoint],
    spec: &Value,
    _token: Option<&str>,
) -> Result<Vec<CheckResult>> {
    let mut results = Vec::new();

    for ep in endpoints.iter().filter(|e| e.requires_auth) {
        let resolved_path = spec::substitute_path_params(&ep.path, &ep.path_params);
        let mut url = format!("{}{}", target.trim_end_matches('/'), resolved_path);

        let query_string = spec::build_query_string(spec, &ep.query_params);
        if !query_string.is_empty() {
            url = format!("{}?{}", url, query_string);
        }

        let mut req = client.request(ep.method.parse().unwrap_or(reqwest::Method::GET), &url);

        if let Some(schema) = &ep.request_body_schema {
            let body = spec::generate_example_body(spec, schema);
            req = req.json(&body);
        }

        let resp = req.send().await;

        match resp {
            Ok(r) => {
                let status = r.status().as_u16();
                if (200..300).contains(&status) {
                    results.push(CheckResult {
                        endpoint: ep.path.clone(),
                        method: ep.method.clone(),
                        check_name: "broken_auth".into(),
                        severity: Severity::High,
                        finding: format!(
                            "Endpoint declares auth required but returned {} (success) without any token, using a real generated request",
                            status
                        ),
                    });
                } else if status != 401 && status != 403 {
                    let body_snippet: String = r
                        .text()
                        .await
                        .unwrap_or_default()
                        .chars()
                        .take(150)
                        .collect();
                    results.push(CheckResult {
                        endpoint: ep.path.clone(),
                        method: ep.method.clone(),
                        check_name: "broken_auth_inconclusive".into(),
                        severity: Severity::Info,
                        finding: format!(
                            "Got {} without a token (inconclusive, not 401/403 either) — response: {}",
                            status, body_snippet
                        ),
                    });
                }
            }
            Err(e) => {
                results.push(CheckResult {
                    endpoint: ep.path.clone(),
                    method: ep.method.clone(),
                    check_name: "broken_auth".into(),
                    severity: Severity::Info,
                    finding: format!("Request failed: {}", e),
                });
            }
        }
    }

    Ok(results)
}
