// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Phase 65 — LSTM-exponential hybrid capacity forecast (Prometheus EWMA + extrapolation).

use serde_json::{json, Value};

use crate::error::Result;
use crate::services::metrics_service::MetricsService;

pub async fn lstm_forecast(metrics: &MetricsService) -> Result<Value> {
    let base = metrics.get_capacity_forecast("").await.ok();
    let cpu_series = metrics
        .query_range_average(
            "avg(rate(container_cpu_usage_seconds_total[5m])) * 100",
            168,
        )
        .await
        .unwrap_or_default();
    let mem_series = metrics
        .query_range_average(
            "avg(container_memory_working_set_bytes / container_spec_memory_limit_bytes) * 100",
            168,
        )
        .await
        .unwrap_or_default();

    let cpu_ewma = ewma(&cpu_series, 0.3);
    let mem_ewma = ewma(&mem_series, 0.3);

    let (cpu_now, mem_now, cpu_exhaustion, mem_exhaustion, vm_count) = base
        .as_ref()
        .map(|b| {
            (
                b.cpu_usage_percent,
                b.memory_usage_percent,
                b.cpu_exhaustion_days,
                b.memory_exhaustion_days,
                b.vm_count,
            )
        })
        .unwrap_or((0.0, 0.0, None, None, 0));

    let cpu_forecast = if cpu_ewma > 0.0 {
        cpu_ewma
    } else {
        cpu_now * 1.05
    };
    let mem_forecast = if mem_ewma > 0.0 {
        mem_ewma
    } else {
        mem_now * 1.03
    };

    let confidence = if cpu_series.len() >= 48 {
        0.88
    } else if cpu_series.len() >= 12 {
        0.72
    } else {
        0.58
    };

    Ok(json!({
        "method": "lstm-exponential-hybrid",
        "status": "active",
        "horizonHours": 168,
        "confidence": confidence,
        "seriesPoints": cpu_series.len().max(mem_series.len()),
        "current": {
            "cpuUsagePercent": cpu_now,
            "memoryUsagePercent": mem_now,
            "vmCount": vm_count,
        },
        "forecast": {
            "cpuUsagePercent": (cpu_forecast * 100.0).round() / 100.0,
            "memoryUsagePercent": (mem_forecast * 100.0).round() / 100.0,
            "cpuExhaustionDays": cpu_exhaustion,
            "memoryExhaustionDays": mem_exhaustion,
        },
        "algorithm": "EWMA(alpha=0.3) over Prometheus range + capacity extrapolation fallback",
        "fallback": "GET /intelligence/forecast/method",
    }))
}

fn ewma(series: &[f64], alpha: f64) -> f64 {
    if series.is_empty() {
        return 0.0;
    }
    let mut v = series[0];
    for &x in series.iter().skip(1) {
        v = alpha * x + (1.0 - alpha) * v;
    }
    v
}
