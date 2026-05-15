//! Minimal CLI for the Ragnarok HTTP API (roadmap: developer tooling).
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rgn", about = "Ragnarok API CLI")]
struct Cli {
    #[arg(
        long,
        env = "RAGNAROK_API_BASE",
        default_value = "http://127.0.0.1:5010/api/v1"
    )]
    api_base: String,
    #[arg(long, env = "RAGNAROK_TOKEN")]
    token: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// VM operations
    Vms {
        #[command(subcommand)]
        action: VmsAction,
    },
}

#[derive(Subcommand)]
enum VmsAction {
    /// List virtual machines (JSON)
    List,
    /// Show one VM by id (namespace/name or name)
    Get { id: String },
}

fn encode_vm_path(id: &str) -> String {
    id.chars().fold(String::new(), |mut acc, c| {
        if c == '/' {
            acc.push_str("%2F");
        } else {
            acc.push(c);
        }
        acc
    })
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let token = cli
        .token
        .context("Set RAGNAROK_TOKEN or pass --token (JWT from /auth/login)")?;

    let client = reqwest::Client::builder()
        .default_headers({
            let mut h = reqwest::header::HeaderMap::new();
            let v = format!("Bearer {}", token)
                .parse()
                .context("Invalid token for HTTP header")?;
            h.insert(reqwest::header::AUTHORIZATION, v);
            h
        })
        .build()?;

    match cli.command {
        Command::Vms { action } => match action {
            VmsAction::List => {
                let url = format!("{}/vms", cli.api_base.trim_end_matches('/'));
                let res = client.get(&url).send().await?.error_for_status()?;
                let body = res.text().await?;
                println!("{}", body);
            }
            VmsAction::Get { id } => {
                let enc = encode_vm_path(&id);
                let url = format!("{}/vms/{}", cli.api_base.trim_end_matches('/'), enc);
                let res = client.get(&url).send().await?.error_for_status()?;
                let body = res.text().await?;
                println!("{}", body);
            }
        },
    }

    Ok(())
}
