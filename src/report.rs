use crate::checks::{CheckResult, Severity};
use anyhow::Result;
use colored::*;

pub fn print_terminal(results: &[CheckResult]) {
    if results.is_empty() {
        println!("{}", "No findings — looks clean!".green());
        return;
    }

    for r in results {
        let severity_str = match r.severity {
            Severity::Info => "INFO".blue(),
            Severity::Low => "LOW".yellow(),
            Severity::Medium => "MEDIUM".truecolor(255, 165, 0),
            Severity::High => "HIGH".red().bold(),
        };

        println!(
            "[{}] {} {} — {} ({})",
            severity_str, r.method, r.endpoint, r.finding, r.check_name
        );
    }

    println!("\n{} findings total", results.len());
}

/// Serializes findings to pretty-printed JSON. CheckResult/Severity
/// already derive Serialize, so this is a straight passthrough.
pub fn to_json(results: &[CheckResult]) -> Result<String> {
    Ok(serde_json::to_string_pretty(results)?)
}

fn severity_label(s: &Severity) -> &'static str {
    match s {
        Severity::Info => "INFO",
        Severity::Low => "LOW",
        Severity::Medium => "MEDIUM",
        Severity::High => "HIGH",
    }
}

/// Renders findings as a Markdown report, grouped by severity (High first),
/// with a summary table at the top.
pub fn to_markdown(results: &[CheckResult], target: &str) -> String {
    let mut md = String::new();

    md.push_str("# API Security Report\n\n");
    md.push_str(&format!("**Target:** `{}`\n\n", target));
    md.push_str(&format!("**Total findings:** {}\n\n", results.len()));

    let count_of = |sev: &str| {
        results
            .iter()
            .filter(|r| severity_label(&r.severity) == sev)
            .count()
    };

    md.push_str("| Severity | Count |\n|---|---|\n");
    for sev in ["HIGH", "MEDIUM", "LOW", "INFO"] {
        md.push_str(&format!("| {} | {} |\n", sev, count_of(sev)));
    }
    md.push('\n');

    for sev in ["HIGH", "MEDIUM", "LOW", "INFO"] {
        let group: Vec<&CheckResult> = results
            .iter()
            .filter(|r| severity_label(&r.severity) == sev)
            .collect();

        if group.is_empty() {
            continue;
        }

        md.push_str(&format!("## {}\n\n", sev));
        for r in group {
            md.push_str(&format!(
                "- **{} {}** — {} (`{}`)\n",
                r.method, r.endpoint, r.finding, r.check_name
            ));
        }
        md.push('\n');
    }

    md
}
