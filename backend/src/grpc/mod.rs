// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Native gRPC server for platform API unification (tonic).

use std::net::SocketAddr;
use std::sync::Arc;

use tonic::{transport::Server, Request, Response, Status};

use crate::ecosystem::phases::catalog;
use crate::namespace_scope::NamespaceScope;
use crate::AppState;

pub mod platform {
    tonic::include_proto!("ragnarok.platform.v1");
}

use platform::platform_service_server::{PlatformService, PlatformServiceServer};
use platform::{
    HealthRequest, HealthResponse, ListVmsRequest, ListVmsResponse, PhaseCatalogRequest,
    PhaseCatalogResponse, PhaseEntry, VmSummary,
};

pub struct PlatformGrpcService {
    state: Arc<AppState>,
}

impl PlatformGrpcService {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }
}

// `Status` (tonic's error type) must be returned as-is to interop with the tonic-generated
// service trait elsewhere in this file — boxing it here wouldn't reduce the actual size
// callers pass around, just add an indirection.
#[allow(clippy::result_large_err)]
fn check_grpc_auth<T>(request: &Request<T>) -> Result<(), Status> {
    let expected = match std::env::var("RAGNAROK_GRPC_AUTH_TOKEN")
        .ok()
        .filter(|v| !v.is_empty())
    {
        Some(t) => t,
        None => return Ok(()),
    };
    let auth = request
        .metadata()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let token = auth.strip_prefix("Bearer ").unwrap_or(auth);
    if token == expected {
        Ok(())
    } else {
        Err(Status::unauthenticated("invalid gRPC auth token"))
    }
}

#[tonic::async_trait]
impl PlatformService for PlatformGrpcService {
    async fn health(
        &self,
        request: Request<HealthRequest>,
    ) -> Result<Response<HealthResponse>, Status> {
        check_grpc_auth(&request)?;
        Ok(Response::new(HealthResponse {
            status: "ok".into(),
            version: std::env::var("RAGNAROK_VERSION")
                .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").into()),
        }))
    }

    async fn phase_catalog(
        &self,
        request: Request<PhaseCatalogRequest>,
    ) -> Result<Response<PhaseCatalogResponse>, Status> {
        check_grpc_auth(&request)?;
        let req = request.into_inner();
        let cat = catalog();
        let from = if req.from_phase == 0 {
            cat.from_phase
        } else {
            req.from_phase
        };
        let to = if req.to_phase == 0 {
            cat.to_phase
        } else {
            req.to_phase
        };
        let phases: Vec<PhaseEntry> = cat
            .phases
            .iter()
            .filter(|p| p.id >= from && p.id <= to)
            .take(100)
            .map(|p| PhaseEntry {
                id: p.id,
                name: p.name.clone(),
                theme: p.theme.clone(),
                status: format!("{:?}", p.status).to_lowercase(),
            })
            .collect();
        Ok(Response::new(PhaseCatalogResponse {
            from_phase: from,
            to_phase: to,
            shipped: cat.shipped,
            phases,
        }))
    }

    async fn list_vms(
        &self,
        request: Request<ListVmsRequest>,
    ) -> Result<Response<ListVmsResponse>, Status> {
        check_grpc_auth(&request)?;
        let limit = request.into_inner().limit;
        let limit = if limit == 0 { 50 } else { limit.min(200) };
        let vms = self
            .state
            .vm_service
            .list_vms_with_scope(None, NamespaceScope::ClusterWide)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;
        let total = vms.len() as u32;
        let summaries: Vec<VmSummary> = vms
            .into_iter()
            .take(limit as usize)
            .map(|vm| VmSummary {
                id: vm.id.clone(),
                name: vm.name.clone(),
                namespace: vm.namespace.clone(),
                status: format!("{:?}", vm.status).to_lowercase(),
            })
            .collect();
        Ok(Response::new(ListVmsResponse {
            total,
            vms: summaries,
        }))
    }
}

pub fn grpc_enabled() -> bool {
    std::env::var("RAGNAROK_GRPC_ENABLED")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn listen_addr() -> String {
    std::env::var("RAGNAROK_GRPC_LISTEN").unwrap_or_else(|_| "0.0.0.0:50051".into())
}

pub fn tls_enabled() -> bool {
    std::env::var("RAGNAROK_GRPC_TLS_CERT")
        .ok()
        .filter(|v| !v.is_empty())
        .is_some()
        && std::env::var("RAGNAROK_GRPC_TLS_KEY")
            .ok()
            .filter(|v| !v.is_empty())
            .is_some()
}

pub async fn run_grpc_server(
    state: AppState,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let state = Arc::new(state);
    if !grpc_enabled() {
        tracing::info!("gRPC server disabled (set RAGNAROK_GRPC_ENABLED=1 to enable)");
        return Ok(());
    }
    let addr: SocketAddr = listen_addr().parse()?;
    tracing::info!(
        "Starting gRPC server on {addr} (tls={}, auth={})",
        tls_enabled(),
        std::env::var("RAGNAROK_GRPC_AUTH_TOKEN")
            .ok()
            .filter(|v| !v.is_empty())
            .is_some()
    );
    let svc = PlatformServiceServer::new(PlatformGrpcService::new(state));
    if tls_enabled() {
        tracing::warn!(
            "RAGNAROK_GRPC_TLS_* set but tonic TLS feature not enabled in this build; serving plain gRPC"
        );
    }
    Server::builder().add_service(svc).serve(addr).await?;
    Ok(())
}
