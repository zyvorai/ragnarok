// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Ragnarok CLI — HTTP API client for VM and platform operations.
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rgn", about = "Ragnarok API CLI", version)]
struct Cli {
    #[arg(
        long,
        env = "RAGNAROK_API_BASE",
        default_value = "http://127.0.0.1:5010/api/v1"
    )]
    api_base: String,
    #[arg(long, env = "RAGNAROK_TOKEN")]
    token: Option<String>,
    #[arg(long, env = "RAGNAROK_CLUSTER_ID")]
    cluster_id: Option<String>,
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
    /// Cluster registry
    Clusters {
        #[command(subcommand)]
        action: ClustersAction,
    },
    /// Backup policies
    Backups {
        #[command(subcommand)]
        action: BackupsAction,
    },
    /// VM templates
    Templates {
        #[command(subcommand)]
        action: TemplatesAction,
    },
    /// GitOps repositories
    Gitops {
        #[command(subcommand)]
        action: GitopsAction,
    },
    /// Resource quotas
    Quotas {
        #[command(subcommand)]
        action: QuotasAction,
    },
    /// Users (admin)
    Users {
        #[command(subcommand)]
        action: UsersAction,
    },
    /// Snapshot schedules
    Snapshots {
        #[command(subcommand)]
        action: SnapshotsAction,
    },
    /// Parse natural language into a VM spec
    Nlp { prompt: String },
    /// Confidential computing (attestation, images, capabilities)
    Confidential {
        #[command(subcommand)]
        action: ConfidentialAction,
    },
    /// Audit log (admin)
    Audit {
        #[arg(long, default_value = "50")]
        limit: u32,
    },
}

#[derive(Subcommand)]
enum VmsAction {
    List,
    Get {
        id: String,
    },
    Create {
        name: String,
        #[arg(long, default_value = "2")]
        cpu: u32,
        #[arg(long, default_value = "4Gi")]
        memory: String,
        #[arg(long, default_value = "20Gi")]
        disk: String,
        #[arg(long, default_value = "quay.io/containerdisks/ubuntu:22.04")]
        image: String,
    },
    Start {
        id: String,
    },
    Stop {
        id: String,
    },
    Delete {
        id: String,
    },
}

#[derive(Subcommand)]
enum ClustersAction {
    List,
    Health { id: String },
}

#[derive(Subcommand)]
enum BackupsAction {
    List,
    Trigger { policy_id: String },
}

#[derive(Subcommand)]
enum TemplatesAction {
    List,
    Get { id: String },
}

#[derive(Subcommand)]
enum GitopsAction {
    List,
    Drift {
        repo_id: String,
    },
    Reconcile {
        repo_id: String,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        prune: bool,
    },
}

#[derive(Subcommand)]
enum QuotasAction {
    List,
}

#[derive(Subcommand)]
enum UsersAction {
    List,
}

#[derive(Subcommand)]
enum ConfidentialAction {
    /// Host + cluster TEE capabilities
    Capabilities,
    /// Explain attestation for a VM
    Explain { vm_id: String },
    /// Sign a measured image into the catalog
    ImageSign {
        name: String,
        path: String,
        #[arg(long, default_value = "cosign://ragnarok")]
        key: String,
    },
    /// Verify image hash against catalog
    ImageVerify { name: String, path: String },
}

#[derive(Subcommand)]
enum SnapshotsAction {
    List,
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

struct ApiClient {
    http: reqwest::Client,
    base: String,
}

impl ApiClient {
    fn new(token: &str, cluster_id: Option<&str>, api_base: &str) -> Result<Self> {
        let mut h = reqwest::header::HeaderMap::new();
        let v = format!("Bearer {}", token)
            .parse()
            .context("Invalid token for HTTP header")?;
        h.insert(reqwest::header::AUTHORIZATION, v);
        if let Some(cid) = cluster_id.filter(|s| !s.is_empty()) {
            h.insert(
                reqwest::header::HeaderName::from_static("x-cluster-id"),
                cid.parse().context("Invalid cluster id header")?,
            );
        }
        let http = reqwest::Client::builder().default_headers(h).build()?;
        Ok(Self {
            http,
            base: api_base.trim_end_matches('/').to_string(),
        })
    }

    async fn get(&self, path: &str) -> Result<String> {
        let url = format!("{}{}", self.base, path);
        Ok(self
            .http
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?)
    }

    async fn post_json(&self, path: &str, body: serde_json::Value) -> Result<String> {
        let url = format!("{}{}", self.base, path);
        Ok(self
            .http
            .post(&url)
            .json(&body)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?)
    }

    async fn post_empty(&self, path: &str) -> Result<String> {
        let url = format!("{}{}", self.base, path);
        Ok(self
            .http
            .post(&url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?)
    }

    async fn delete(&self, path: &str) -> Result<()> {
        let url = format!("{}{}", self.base, path);
        self.http.delete(&url).send().await?.error_for_status()?;
        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let token = cli
        .token
        .context("Set RAGNAROK_TOKEN or pass --token (JWT from /auth/login)")?;
    let api = ApiClient::new(&token, cli.cluster_id.as_deref(), &cli.api_base)?;

    match cli.command {
        Command::Vms { action } => match action {
            VmsAction::List => println!("{}", api.get("/vms").await?),
            VmsAction::Get { id } => {
                println!(
                    "{}",
                    api.get(&format!("/vms/{}", encode_vm_path(&id))).await?
                )
            }
            VmsAction::Create {
                name,
                cpu,
                memory,
                disk,
                image,
            } => {
                let body = serde_json::json!({
                    "name": name, "cpu": cpu, "memory": memory, "disk": disk, "image": image
                });
                println!("{}", api.post_json("/vms", body).await?);
            }
            VmsAction::Start { id } => {
                println!(
                    "{}",
                    api.post_empty(&format!("/vms/{}/start", encode_vm_path(&id)))
                        .await?
                );
            }
            VmsAction::Stop { id } => {
                println!(
                    "{}",
                    api.post_empty(&format!("/vms/{}/stop", encode_vm_path(&id)))
                        .await?
                );
            }
            VmsAction::Delete { id } => {
                api.delete(&format!("/vms/{}", encode_vm_path(&id))).await?;
                println!("deleted {}", id);
            }
        },
        Command::Clusters { action } => match action {
            ClustersAction::List => println!("{}", api.get("/clusters").await?),
            ClustersAction::Health { id } => {
                println!("{}", api.get(&format!("/clusters/{}/health", id)).await?)
            }
        },
        Command::Backups { action } => match action {
            BackupsAction::List => println!("{}", api.get("/backups/policies").await?),
            BackupsAction::Trigger { policy_id } => println!(
                "{}",
                api.post_empty(&format!("/backups/policies/{}/trigger", policy_id))
                    .await?
            ),
        },
        Command::Templates { action } => match action {
            TemplatesAction::List => println!("{}", api.get("/templates").await?),
            TemplatesAction::Get { id } => {
                println!("{}", api.get(&format!("/templates/{}", id)).await?)
            }
        },
        Command::Gitops { action } => match action {
            GitopsAction::List => println!("{}", api.get("/gitops/repositories").await?),
            GitopsAction::Drift { repo_id } => {
                println!(
                    "{}",
                    api.get(&format!("/gitops/repositories/{}/drift", repo_id))
                        .await?
                )
            }
            GitopsAction::Reconcile {
                repo_id,
                dry_run,
                prune,
            } => {
                let q = format!("?dry_run={}&prune={}", dry_run, prune);
                println!(
                    "{}",
                    api.post_empty(&format!("/gitops/repositories/{}/reconcile{}", repo_id, q))
                        .await?
                );
            }
        },
        Command::Quotas { action } => match action {
            QuotasAction::List => println!("{}", api.get("/quotas").await?),
        },
        Command::Users { action } => match action {
            UsersAction::List => println!("{}", api.get("/users").await?),
        },
        Command::Snapshots { action } => match action {
            SnapshotsAction::List => println!("{}", api.get("/snapshot-schedules").await?),
        },
        Command::Nlp { prompt } => {
            let body = serde_json::json!({ "prompt": prompt });
            println!("{}", api.post_json("/ai/nlp/parse", body).await?);
        }
        Command::Confidential { action } => match action {
            ConfidentialAction::Capabilities => {
                println!("{}", api.get("/confidential/capabilities").await?);
            }
            ConfidentialAction::Explain { vm_id } => {
                println!(
                    "{}",
                    api.get(&format!(
                        "/confidential/attestation/{}/explain",
                        encode_vm_path(&vm_id)
                    ))
                    .await?
                );
            }
            ConfidentialAction::ImageSign { name, path, key } => {
                let body = serde_json::json!({
                    "name": name,
                    "path": path,
                    "signing_key_id": key,
                });
                println!(
                    "{}",
                    api.post_json("/confidential/images/sign", body).await?
                );
            }
            ConfidentialAction::ImageVerify { name, path } => {
                println!("Use GET /confidential/images and compare digest for {name} at {path}");
            }
        },
        Command::Audit { limit } => {
            println!("{}", api.get(&format!("/audit?per_page={}", limit)).await?);
        }
    }
    Ok(())
}
