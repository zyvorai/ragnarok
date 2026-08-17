// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use prometheus::{
    Encoder, HistogramOpts, HistogramVec, IntCounterVec, Opts, Registry, TextEncoder,
};
use std::sync::OnceLock;
use std::time::Instant;

static METRICS: OnceLock<PrometheusMetrics> = OnceLock::new();

struct PrometheusMetrics {
    registry: Registry,
    request_count: IntCounterVec,
    request_duration: HistogramVec,
    error_count: IntCounterVec,
}

impl PrometheusMetrics {
    fn new() -> Self {
        let registry = Registry::new();

        let request_count = IntCounterVec::new(
            Opts::new("ragnarok_http_requests_total", "Total HTTP requests"),
            &["method", "path", "status"],
        )
        .expect("request_count metric is valid");

        let request_duration = HistogramVec::new(
            HistogramOpts::new(
                "ragnarok_http_request_duration_seconds",
                "HTTP request latency in seconds",
            )
            .buckets(vec![
                0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
            ]),
            &["method", "path"],
        )
        .expect("request_duration metric is valid");

        let error_count = IntCounterVec::new(
            Opts::new(
                "ragnarok_http_errors_total",
                "Total HTTP error responses (4xx, 5xx)",
            ),
            &["method", "path", "status"],
        )
        .expect("error_count metric is valid");

        registry
            .register(Box::new(request_count.clone()))
            .expect("register request_count");
        registry
            .register(Box::new(request_duration.clone()))
            .expect("register request_duration");
        registry
            .register(Box::new(error_count.clone()))
            .expect("register error_count");

        Self {
            registry,
            request_count,
            request_duration,
            error_count,
        }
    }
}

fn metrics() -> &'static PrometheusMetrics {
    METRICS.get_or_init(PrometheusMetrics::new)
}

/// Normalize path to prevent high-cardinality labels.
/// Replaces dynamic path segments (VM IDs, plugin IDs) with `:id`.
fn normalize_path(path: &str) -> String {
    let segments: Vec<&str> = path.split('/').collect();
    let normalized: Vec<String> = segments
        .iter()
        .enumerate()
        .map(|(i, seg)| {
            if i > 0 {
                let prev = segments.get(i - 1).unwrap_or(&"");
                if matches!(*prev, "vms" | "plugins" | "migrations" | "volumes")
                    && !seg.is_empty()
                    && !matches!(
                        *seg,
                        "bulk"
                            | "start"
                            | "stop"
                            | "restart"
                            | "pause"
                            | "resume"
                            | "snapshot"
                            | "clone"
                            | "migrate"
                            | "baseline"
                            | "metrics"
                            | "console"
                            | "state"
                            | "root-cause"
                            | "changes"
                            | "drift"
                            | "topology"
                            | "security"
                            | "yaml"
                            | "pod"
                            | "guest"
                            | "events"
                            | "network-debug"
                            | "storage-intelligence"
                            | "toggle"
                            | "networks"
                            | "volumes"
                            | "create"
                    )
                {
                    return ":id".to_string();
                }
            }
            seg.to_string()
        })
        .collect();
    normalized.join("/")
}

/// Middleware that records request count, duration, and error metrics.
pub async fn track_metrics(req: Request, next: Next) -> Response {
    let method = req.method().to_string();
    let path = normalize_path(req.uri().path());
    let start = Instant::now();

    let response = next.run(req).await;

    let duration = start.elapsed().as_secs_f64();
    let status = response.status().as_u16().to_string();

    let m = metrics();
    m.request_count
        .with_label_values(&[&method, &path, &status])
        .inc();
    m.request_duration
        .with_label_values(&[&method, &path])
        .observe(duration);

    if response.status().is_client_error() || response.status().is_server_error() {
        m.error_count
            .with_label_values(&[&method, &path, &status])
            .inc();
    }

    response
}

/// Handler for `GET /metrics` — returns Prometheus text format.
pub async fn metrics_handler() -> impl IntoResponse {
    let m = metrics();
    let encoder = TextEncoder::new();
    let metric_families = m.registry.gather();
    let mut buffer = Vec::new();
    encoder
        .encode(&metric_families, &mut buffer)
        .expect("encode metrics");

    (
        StatusCode::OK,
        [("content-type", "text/plain; version=0.0.4; charset=utf-8")],
        buffer,
    )
}
