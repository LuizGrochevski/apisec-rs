use anyhow::Result;
use reqwest::Client;
use serde_json::Value;

use super::{CheckResult, Severity};
use crate::spec::{self, Endpoint};

const TEST_IDS: &[&str] = &["1", "2", "3", "9999"];

/// Heuristic IDOR / broken object-level authorization (BOLA) check.
/// For GET endpoints with exactly one ID-like path param, tries several
/// different ID values and flags it if multiple return success — meaning
/// the API returns data for arbitrary IDs with no observable ownership
/// differentiation. This can't fully confirm IDOR without two distinct
/// user accounts, so findings are Medium severity for manual verification,
/// not a definitive High.
pub async fn run(
    client: &Client,
    target: &str,
    endpoints: &[Endpoint],
    spec: &Value,
    token: Option<&str>,
) -> Result<Vec<CheckResult>> {
    let mut results = Vec::new();

    for ep in endpoints {
        if ep.method != "GET" {
            continue;
        }

        let id_params: Vec<&String> = ep
            .path_params
            .iter()
            .filter(|p| p.to_lowercase().contains("id"))
            .collect();
        if id_params.len() != 1 {
            continue;
        }
        let id_param = id_params[0];

        let mut successes = Vec::new();

        for test_id in TEST_IDS {
            let placeholder = format!("{{{}}}", id_param);
            let path = ep.path.replace(&placeholder, test_id);
            let mut url = format!("{}{}", target.trim_end_matches('/'), path);

            let query_string = spec::build_query_string(spec, &ep.query_params);
            if !query_string.is_empty() {
                url = format!("{}?{}", url, query_string);
            }

            let mut req = client.get(&url);
            if let Some(t) = token {
                req = req.bearer_auth(t);
            }

            if let Ok(r) = req.send().await {
                if r.status().is_success() {
                    successes.push(test_id.to_string());
                }
            }
        }

        if successes.len() >= 2 {
            results.push(CheckResult {
                endpoint: ep.path.clone(),
                method: ep.method.clone(),
                check_name: "possible_idor".into(),
                severity: Severity::Medium,
                finding: format!(
                    "Returned success for {} different {} values ({}) with no observable ownership check — possible IDOR/BOLA (OWASP API1). Confirm manually with two distinct user accounts.",
                    successes.len(), id_param, successes.join(", ")
                ),
            });
        }
    }

    Ok(results)
}
