// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Who may call what. Every request here is refused or answered before the
//! server needs a cluster.

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Request, StatusCode};
use ragnarok::config::Config;
use ragnarok::db::connect_and_migrate;
use ragnarok::models::{Role, User};
use ragnarok::{app, AppState};
use tower::ServiceExt;

async fn state() -> AppState {
    let dir = tempfile::tempdir().unwrap();
    let url = format!("sqlite:{}?mode=rwc", dir.path().join("t.db").display());
    std::mem::forget(dir);
    let mut config = Config::from_env().unwrap();
    config.jwt_secret = "test-secret".into();
    config.default_namespace = "default".into();
    AppState::new(config, connect_and_migrate(&url).await.unwrap())
}

fn token(state: &AppState, role: Role) -> String {
    let user = User {
        id: "u1".into(),
        username: "someone".into(),
        email: "someone@example.com".into(),
        role,
        allowed_namespaces: vec![],
        extra_permissions: vec![],
        custom_role_id: None,
        created_at: chrono::Utc::now(),
    };
    state.auth_service.generate_token(&user).unwrap()
}

async fn call(role: Option<Role>, method: &str, path: &str, body: &str) -> StatusCode {
    let state = state().await;
    let mut req = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json");
    if let Some(role) = role {
        req = req.header("authorization", format!("Bearer {}", token(&state, role)));
    }
    app::router(state)
        .layer(MockConnectInfo(std::net::SocketAddr::from((
            [127, 0, 0, 1],
            9,
        ))))
        .oneshot(req.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap()
        .status()
}

const POD: &str = r#"{"name":"p","namespace":"default","runtimePoolRef":"kata","image":"busybox"}"#;
const OTHER_NS: &str =
    r#"{"name":"p","namespace":"kube-system","runtimePoolRef":"kata","image":"busybox"}"#;
const ANNOTATED: &str = r#"{"name":"p","namespace":"default","runtimePoolRef":"kata","image":"busybox","annotations":{"a":"b"}}"#;
const POOL: &str = r#"{"name":"mine","displayName":"Mine","runtimeClass":"kata-qemu"}"#;

#[tokio::test]
async fn anonymous_callers_are_rejected() {
    for (m, p) in [
        ("GET", "/api/v1/kata/workloads"),
        ("POST", "/api/v1/kata/workloads"),
    ] {
        assert_eq!(call(None, m, p, POD).await, StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn viewers_cannot_change_anything() {
    let v = || Some(Role::Viewer);
    let forbidden = StatusCode::FORBIDDEN;
    assert_eq!(
        call(v(), "POST", "/api/v1/kata/workloads", POD).await,
        forbidden
    );
    assert_eq!(
        call(v(), "DELETE", "/api/v1/kata/workloads/default/p", "").await,
        forbidden
    );
    assert_eq!(
        call(v(), "POST", "/api/v1/kata/pools", POOL).await,
        forbidden
    );
    assert_eq!(
        call(v(), "DELETE", "/api/v1/kata/pools/mine", "").await,
        forbidden
    );
}

#[tokio::test]
async fn developers_stay_in_their_namespaces() {
    let d = || Some(Role::Developer);
    let forbidden = StatusCode::FORBIDDEN;
    assert_eq!(
        call(d(), "POST", "/api/v1/kata/workloads", OTHER_NS).await,
        forbidden
    );
    assert_eq!(
        call(d(), "DELETE", "/api/v1/kata/workloads/kube-system/p", "").await,
        forbidden
    );
    assert_eq!(
        call(d(), "POST", "/api/v1/kata/workloads", ANNOTATED).await,
        forbidden
    );
    assert_eq!(
        call(d(), "POST", "/api/v1/kata/pools", POOL).await,
        forbidden
    );
}

#[tokio::test]
async fn templates_and_digest_check_need_no_cluster() {
    let v = || Some(Role::Viewer);
    assert_eq!(
        call(v(), "GET", "/api/v1/kata/templates", "").await,
        StatusCode::OK
    );
    let body = r#"{"launchDigest":"abc"}"#;
    assert_eq!(
        call(v(), "POST", "/api/v1/kata/digest-check", body).await,
        StatusCode::OK
    );
}
