use anyhow::Result;
use clap::Parser;

mod checks;
mod report;
mod spec;

#[derive(Parser)]
#[command(
    name = "apisec-rs",
    about = "API security tester driven by OpenAPI/Swagger specs"
)]
struct Cli {
    /// Path to local spec file (json/yaml) or URL to a spec
    #[arg(short, long)]
    spec: String,

    /// Base URL of the running API (target to test)
    #[arg(short, long)]
    target: String,

    /// Optional bearer token to test authenticated endpoints
    #[arg(long)]
    token: Option<String>,

    /// Additional export format: json or markdown
    #[arg(long, value_parser = ["json", "markdown"])]
    output: Option<String>,

    /// File path to write the exported report to (required if --output is set)
    #[arg(long)]
    out_file: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let spec_source = spec::load_spec(&cli.spec).await?;
    let endpoints = spec::parse_endpoints(&spec_source)?;

    println!("Loaded {} endpoints from spec", endpoints.len());

    let client = reqwest::Client::new();
    let results = checks::run_all(
        &client,
        &cli.target,
        &endpoints,
        &spec_source,
        cli.token.as_deref(),
    )
    .await?;

    report::print_terminal(&results);

    if let Some(format) = cli.output {
        let out_path = cli.out_file.unwrap_or_else(|| {
            if format == "json" {
                "report.json".to_string()
            } else {
                "report.md".to_string()
            }
        });

        let content = match format.as_str() {
            "json" => report::to_json(&results)?,
            "markdown" => report::to_markdown(&results, &cli.target),
            _ => unreachable!(),
        };

        std::fs::write(&out_path, content)?;
        println!("\nReport written to {}", out_path);
    }

    Ok(())
}
