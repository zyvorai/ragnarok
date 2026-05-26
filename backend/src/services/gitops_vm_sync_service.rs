// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::path::Path;

use git2::build::RepoBuilder;
use git2::FetchOptions;
use kube::api::{Api, PostParams};
use serde::Deserialize;
use serde_json::Value;
use sqlx::FromRow;

use crate::db::DbPool;
use crate::error::{AppError, Result};
use crate::kube::virt::{self, VirtualMachine};
use crate::services::cluster_kube::ClusterKube;
use crate::services::cluster_manager::ClusterManager;
use std::sync::Arc;

#[derive(Debug, Clone, serde::Serialize)]
pub struct GitopsVmManifest {
    pub name: String,
    pub namespace: String,
    pub api_version: String,
}

/// VM manifest discovered in Git with its source file path.
struct ScannedVm {
    manifest: GitopsVmManifest,
    file_path: std::path::PathBuf,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct GitopsReconcileResult {
    pub applied: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
    pub manifests: Vec<GitopsVmManifest>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct GitopsDriftReport {
    pub only_in_git: Vec<GitopsVmManifest>,
    pub only_in_cluster: Vec<GitopsVmManifest>,
    pub in_sync: Vec<GitopsVmManifest>,
}

#[derive(FromRow)]
struct RepoRow {
    repo_url: String,
    branch: String,
    path: String,
    cluster_id: Option<String>,
    auth_token: Option<String>,
}

pub struct GitopsVmSyncService {
    kube: ClusterKube,
    db: DbPool,
}

impl GitopsVmSyncService {
    pub fn new(clusters: Arc<ClusterManager>, db: DbPool) -> Self {
        Self {
            kube: ClusterKube::new(clusters),
            db,
        }
    }

    pub async fn list_manifests(&self, repository_id: &str) -> Result<Vec<GitopsVmManifest>> {
        let repo = self.load_repo(repository_id).await?;
        let dir = Self::clone_repo(
            &repo.repo_url,
            &repo.branch,
            repo.auth_token.as_deref(),
        )?;
        let base = dir.join(&repo.path);
        Ok(Self::scan_vm_manifests(&base)?)
    }

    pub async fn drift_report(&self, repository_id: &str) -> Result<GitopsDriftReport> {
        let repo = self.load_repo(repository_id).await?;
        let git_manifests = {
            let dir = Self::clone_repo(&repo.repo_url, &repo.branch, repo.auth_token.as_deref())?;
            Self::scan_vm_manifests(&dir.join(&repo.path))?
        };

        let client = self.kube.client(repo.cluster_id.as_deref()).await?;
        let git_set: std::collections::HashSet<_> = git_manifests
            .iter()
            .map(|m| format!("{}/{}", m.namespace, m.name))
            .collect();

        let mut only_in_cluster = Vec::new();
        let mut cluster_vms = Vec::new();
        if let Ok(vms) = crate::kube::scoped_list::list_vms(
            client.clone(),
            &crate::namespace_scope::NamespaceScope::ClusterWide,
        )
        .await
        {
            for vm in vms {
                let name = vm.metadata.name.unwrap_or_default();
                let namespace = vm
                    .metadata
                    .namespace
                    .unwrap_or_else(|| "default".to_string());
                cluster_vms.push(GitopsVmManifest {
                    name,
                    namespace,
                    api_version: "kubevirt.io/v1".to_string(),
                });
            }
        }

        let mut only_in_git = Vec::new();
        let mut in_sync = Vec::new();
        for m in &git_manifests {
            let key = format!("{}/{}", m.namespace, m.name);
            if cluster_vms.iter().any(|c| format!("{}/{}", c.namespace, c.name) == key) {
                in_sync.push(m.clone());
            } else {
                only_in_git.push(m.clone());
            }
        }

        for c in cluster_vms {
            let key = format!("{}/{}", c.namespace, c.name);
            if !git_set.contains(&key) {
                only_in_cluster.push(c);
            }
        }

        Ok(GitopsDriftReport {
            only_in_git,
            only_in_cluster,
            in_sync,
        })
    }

    pub async fn reconcile_repository(
        &self,
        repository_id: &str,
        dry_run: bool,
        prune: bool,
    ) -> Result<GitopsReconcileResult> {
        let repo = self.load_repo(repository_id).await?;
        let dir = Self::clone_repo(&repo.repo_url, &repo.branch, repo.auth_token.as_deref())?;
        let base = dir.join(&repo.path);
        let scanned = Self::scan_vm_files(&base)?;
        let manifests: Vec<GitopsVmManifest> = scanned.iter().map(|s| s.manifest.clone()).collect();

        let client = self
            .kube
            .client(repo.cluster_id.as_deref())
            .await?;

        let mut applied = 0usize;
        let mut skipped = 0usize;
        let mut errors = Vec::new();

        for entry in &scanned {
            let m = &entry.manifest;
            if dry_run {
                skipped += 1;
                self.log_reconcile(repository_id, &m.name, &m.namespace, "dry_run", "ok", None)
                    .await;
                continue;
            }

            let content = std::fs::read_to_string(&entry.file_path).map_err(|e| {
                AppError::Internal(format!(
                    "Read manifest {}: {}",
                    entry.file_path.display(),
                    e
                ))
            })?;
            let vm: VirtualMachine = serde_yaml::from_str(&content).map_err(|e| {
                AppError::ValidationError(format!("Invalid VM YAML for {}: {}", m.name, e))
            })?;

            let api: Api<VirtualMachine> = Api::namespaced(client.clone(), &m.namespace);
            match api.get(&m.name).await {
                Ok(_) => {
                    let _ = api
                        .replace(&m.name, &PostParams::default(), &vm)
                        .await
                        .map_err(|e| AppError::Internal(e.to_string()))?;
                    applied += 1;
                    self.log_reconcile(
                        repository_id,
                        &m.name,
                        &m.namespace,
                        "updated",
                        "ok",
                        None,
                    )
                    .await;
                }
                Err(kube::Error::Api(a)) if a.code == 404 => {
                    let _ = virt::create_vm(client.clone(), &m.namespace, vm)
                        .await
                        .map_err(|e| AppError::Internal(e.to_string()))?;
                    applied += 1;
                    self.log_reconcile(
                        repository_id,
                        &m.name,
                        &m.namespace,
                        "created",
                        "ok",
                        None,
                    )
                    .await;
                }
                Err(e) => {
                    let msg = e.to_string();
                    errors.push(format!("{}: {}", m.name, msg));
                    self.log_reconcile(
                        repository_id,
                        &m.name,
                        &m.namespace,
                        "error",
                        "failed",
                        Some(&msg),
                    )
                    .await;
                }
            }
        }

        if prune && !dry_run {
            let git_set: std::collections::HashSet<_> = manifests
                .iter()
                .map(|m| format!("{}/{}", m.namespace, m.name))
                .collect();
            let namespaces: std::collections::HashSet<_> =
                manifests.iter().map(|m| m.namespace.as_str()).collect();
            for ns in namespaces {
                if let Ok(vms) = crate::kube::virt::list_vms(client.clone(), ns).await {
                    for vm in vms {
                        let name = vm.metadata.name.clone().unwrap_or_default();
                        let key = format!("{}/{}", ns, name);
                        if !git_set.contains(&key) {
                            let api: Api<VirtualMachine> = Api::namespaced(client.clone(), ns);
                            if let Err(e) = api.delete(&name, &kube::api::DeleteParams::default()).await {
                                errors.push(format!("prune {}: {}", name, e));
                            } else {
                                self.log_reconcile(
                                    repository_id,
                                    &name,
                                    ns,
                                    "pruned",
                                    "ok",
                                    None,
                                )
                                .await;
                            }
                        }
                    }
                }
            }
        }

        Ok(GitopsReconcileResult {
            applied,
            skipped,
            errors,
            manifests,
        })
    }

    async fn load_repo(&self, repository_id: &str) -> Result<RepoRow> {
        sqlx::query_as::<_, RepoRow>(
            "SELECT repo_url, branch, path, cluster_id, auth_token FROM gitops_repositories WHERE id = ?",
        )
        .bind(repository_id)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Load gitops repo: {}", e)))?
        .ok_or_else(|| AppError::NotFound(format!("GitOps repository '{}' not found", repository_id)))
    }

    fn clone_repo(url: &str, branch: &str, token: Option<&str>) -> Result<std::path::PathBuf> {
        let tmp = tempfile::tempdir()
            .map_err(|e| AppError::Internal(format!("tempdir: {}", e)))?;
        let path = tmp.path().to_path_buf();
        let mut fo = FetchOptions::new();
        fo.download_tags(git2::AutotagOption::All);

        if let Some(tok) = token.filter(|t| !t.is_empty()) {
            let mut callbacks = git2::RemoteCallbacks::new();
            let token = tok.to_string();
            callbacks.credentials(move |_url, username_from_url, _allowed| {
                git2::Cred::userpass_plaintext(username_from_url.unwrap_or("git"), &token)
            });
            fo.remote_callbacks(callbacks);
        }

        let repo = RepoBuilder::new()
            .branch(branch)
            .fetch_options(fo)
            .clone(url, &path)
            .map_err(|e| {
                AppError::ValidationError(format!(
                    "Git clone failed (check URL/branch and network): {}",
                    e
                ))
            })?;

        std::mem::forget(tmp);
        let _ = repo;
        Ok(path)
    }

    fn scan_vm_manifests(base: &Path) -> Result<Vec<GitopsVmManifest>> {
        Ok(Self::scan_vm_files(base)?
            .into_iter()
            .map(|s| s.manifest)
            .collect())
    }

    fn scan_vm_files(base: &Path) -> Result<Vec<ScannedVm>> {
        let mut out = Vec::new();
        if !base.exists() {
            return Ok(out);
        }
        Self::walk_yaml(base, &mut out)?;
        Ok(out)
    }

    fn walk_yaml(dir: &Path, out: &mut Vec<ScannedVm>) -> Result<()> {
        if dir.is_file() {
            if let Some(ext) = dir.extension().and_then(|e| e.to_str()) {
                if ext == "yaml" || ext == "yml" {
                    Self::parse_file(dir, out)?;
                }
            }
            return Ok(());
        }
        if !dir.is_dir() {
            return Ok(());
        }
        for entry in std::fs::read_dir(dir).map_err(|e| AppError::Internal(e.to_string()))? {
            let entry = entry.map_err(|e| AppError::Internal(e.to_string()))?;
            Self::walk_yaml(&entry.path(), out)?;
        }
        Ok(())
    }

    fn parse_file(path: &Path, out: &mut Vec<ScannedVm>) -> Result<()> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| AppError::Internal(format!("read {}: {}", path.display(), e)))?;
        for doc in serde_yaml::Deserializer::from_str(&content) {
            let v: Value = Value::deserialize(doc)
                .map_err(|e| AppError::ValidationError(format!("YAML parse: {}", e)))?;
            if v.get("kind").and_then(|k| k.as_str()) != Some("VirtualMachine") {
                continue;
            }
            let name = v
                .pointer("/metadata/name")
                .and_then(|n| n.as_str())
                .unwrap_or("")
                .to_string();
            let namespace = v
                .pointer("/metadata/namespace")
                .and_then(|n| n.as_str())
                .unwrap_or("default")
                .to_string();
            if name.is_empty() {
                continue;
            }
            let api_version = v
                .get("apiVersion")
                .and_then(|a| a.as_str())
                .unwrap_or("kubevirt.io/v1")
                .to_string();
            out.push(ScannedVm {
                manifest: GitopsVmManifest {
                    name,
                    namespace,
                    api_version,
                },
                file_path: path.to_path_buf(),
            });
        }
        Ok(())
    }

    async fn log_reconcile(
        &self,
        repository_id: &str,
        vm_name: &str,
        namespace: &str,
        action: &str,
        status: &str,
        message: Option<&str>,
    ) {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        let _ = sqlx::query(
            "INSERT INTO gitops_vm_reconcile (id, repository_id, vm_name, namespace, action, status, message, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(repository_id)
        .bind(vm_name)
        .bind(namespace)
        .bind(action)
        .bind(status)
        .bind(message)
        .bind(&now)
        .execute(&self.db)
        .await;
    }
}
