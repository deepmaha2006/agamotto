mod models;
mod scanner;
mod modules;
mod api;
mod cli;
mod output;

use anyhow::Result;
use clap::Parser;
use colored::*;

use crate::cli::{Cli, Commands};
use crate::scanner::{AsyncScanner, ScannerConfig};

#[tokio::main]
async fn main() -> Result<()> {
    // Init tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::WARN.into()),
        )
        .with_target(false)
        .init();

    let cli = Cli::parse();

    match cli.command {
        None => {
            print_banner();
            println!("{}", "  Use --help for usage information".dimmed());
            return Ok(());
        }

        Some(Commands::Serve { port, host }) => {
            let addr = format!("{}:{}", host, port);
            println!();
            println!("  {}  {}", "AGAMOTTO".bright_green().bold(), "Web Server".dimmed());
            println!("  {} http://localhost:{}", "→".green(), port);
            println!();
            let router = crate::api::routes::build_router();
            let listener = tokio::net::TcpListener::bind(&addr).await?;
            axum::serve(listener, router).await?;
        }

        Some(Commands::Username {
            username, categories, nsfw, timeout, concurrent, proxy, output, json, csv, not_found,
        }) => {
            print_banner();
            println!("  {} {}", "Target username:".cyan(), username.bright_white().bold());

            let cat_list: Option<Vec<String>> = categories.as_deref()
                .filter(|s| !s.is_empty())
                .map(|s| s.split(',').map(|c| c.trim().to_string()).collect());

            let config = ScannerConfig {
                max_concurrent: concurrent,
                timeout_secs: timeout,
                proxy,
                delay_ms: 0,
            };
            let scanner = AsyncScanner::new(config)?;

            let result = crate::modules::username::scan_username(
                &username, &scanner, cat_list, nsfw, None,
            ).await?;

            output::print_username_results(&result, not_found);

            let out_dir = output.unwrap_or_else(|| ".".to_string());
            std::fs::create_dir_all(&out_dir)?;

            if json {
                let path = format!("{}/nexus_{}_{}.json", out_dir, username, timestamp());
                std::fs::write(&path, serde_json::to_string_pretty(&result)?)?;
                println!("  {} {}", "Saved JSON:".dimmed(), path);
            }
            if csv {
                let path = format!("{}/nexus_{}_{}.csv", out_dir, username, timestamp());
                output::save_csv(&result, &path)?;
                println!("  {} {}", "Saved CSV:".dimmed(), path);
            }

            println!();
            println!("  {} {} found  {} scanned  {:.2}s",
                "✓".green().bold(),
                result.found.len().to_string().bright_green(),
                result.total_sites.to_string().dimmed(),
                result.scan_time
            );
        }

        Some(Commands::Email { email, also_username: _, timeout }) => {
            print_banner();
            println!("  {} {}", "Target email:".cyan(), email.bright_white().bold());

            let config = ScannerConfig { timeout_secs: timeout, ..Default::default() };
            let scanner = AsyncScanner::new(config)?;
            let client = build_client(timeout);

            let result = crate::modules::email::scan_email(&email, &scanner, &client).await?;
            output::print_email_results(&result);
        }

        Some(Commands::Domain { target, timeout, json, output }) => {
            print_banner();
            println!("  {} {}", "Target domain:".cyan(), target.bright_white().bold());

            let client = build_client(timeout);
            let result = crate::modules::domain::scan_domain(&target, &client).await?;
            output::print_domain_results(&result);

            if json {
                let out_dir = output.unwrap_or_else(|| ".".to_string());
                let path = format!("{}/nexus_domain_{}_{}.json", out_dir, target.replace('.', "_"), timestamp());
                std::fs::write(&path, serde_json::to_string_pretty(&result)?)?;
                println!("  {} {}", "Saved:".dimmed(), path);
            }
        }

        Some(Commands::Image { target, mode }) => {
            print_banner();
            println!("  {} {}", "Target image:".cyan(), target.bright_white().bold());

            let client = build_client(15);
            let params = serde_json::json!({ "image_url": target, "mode": mode });
            let result = crate::modules::image::analyze_image(&params, &client).await?;
            output::print_image_results(&result);
        }

        Some(Commands::Phone { number, country, timeout: _ }) => {
            print_banner();
            println!("  {} {}", "Looking up:".cyan(), number.bright_white().bold());
            println!("  Phone scanning is available in the Python CLI (phonenumbers library).");
            println!("  Run: python nexus.py phone \"{}\" --country {}", number, country);
        }

        Some(Commands::Person { name, location: _, company: _ }) => {
            print_banner();
            println!("  {} {}", "Searching for:".cyan(), name.bright_white().bold());
            println!("  Person search is available in the Python CLI.");
            println!("  Run: python nexus.py person \"{}\"", name);
        }

        Some(Commands::Android { query, r#type }) => {
            print_banner();
            println!("  {} {}", "Searching Android:".cyan(), query.bright_white().bold());
            println!("  Android search is available in the Python CLI.");
            println!("  Run: python nexus.py android \"{}\" --type {}", query, r#type);
        }
    }

    Ok(())
}

fn print_banner() {
    println!();
    println!("{}", " █████╗  ██████╗  █████╗ ███╗   ███╗ ██████╗ ████████╗████████╗ ██████╗ ".bright_green());
    println!("{}", "██╔══██╗██╔════╝ ██╔══██╗████╗ ████║██╔═══██╗╚══██╔══╝╚══██╔══╝██╔═══██╗".bright_green());
    println!("{}", "███████║██║  ███╗███████║██╔████╔██║██║   ██║   ██║      ██║   ██║   ██║".bright_green());
    println!("{}", "██╔══██║██║   ██║██╔══██║██║╚██╔╝██║██║   ██║   ██║      ██║   ██║   ██║".green());
    println!("{}", "██║  ██║╚██████╔╝██║  ██║██║ ╚═╝ ██║╚██████╔╝   ██║      ██║   ╚██████╔╝".green());
    println!("{}", "╚═╝  ╚═╝ ╚═════╝ ╚═╝  ╚═╝╚═╝     ╚═╝ ╚═════╝    ╚═╝      ╚═╝    ╚═════╝ ".green());
    println!();
    println!("  {}  {}",
        "The Eye of Agamotto".bright_yellow(),
        "— See beyond the ordinary".dimmed(),
    );
    println!("  {}  {}",
        "Open Source Intelligence".dimmed(),
        "v1.0".bright_white(),
    );
    println!();
}

fn build_client(timeout_secs: u64) -> reqwest::Client {
    reqwest::ClientBuilder::new()
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .user_agent("Mozilla/5.0 (NexusOSINT/2.0)")
        .build()
        .expect("failed to build HTTP client")
}

fn timestamp() -> String {
    chrono::Local::now().format("%Y%m%d_%H%M%S").to_string()
}
