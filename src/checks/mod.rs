mod auth;
mod headers;
mod rate_limit;
mod idor;

use anyhow::Result;
use reqwest::Client;
use serde::Serialize;
use serde_json::Value;

use crate::spec::Endpoint;

#[derive(Debug, Serialize)]
pub struct CheckResult {
    pub endpoint: String,
    pub method: String,
    pub check_name: String,
    pub severity: Severity,
    pub finding: String,
}

#[derive(Debug, Serialize, Clone, Copy)]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
}

pub async fn run_all(
    client: &Client,
    target: &str,
    endpoints: &[Endpoint],
    spec: &Value,
    token: Option<&str>,
) -> Result<Vec<CheckResult>> {
    let mut results = Vec::new();

    results.extend(auth::run(client, target, endpoints, spec, token).await?);
    results.extend(headers::run(client, target, endpoints).await?);
    results.extend(rate_limit::run(client, target, endpoints).await?);
    results.extend(idor::run(client, target, endpoints, spec, token).await?);

    Ok(results)
}
