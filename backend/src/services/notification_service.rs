// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use reqwest::Client;
use serde_json::json;
use crate::db::DbPool;
use tracing::{info, warn};

use crate::error::Result;
use crate::services::incident_service::Incident;

#[derive(sqlx::FromRow)]
struct ChannelRow {
    name: String,
    channel_type: String,
    config: String,
    events: String,
}

pub struct NotificationService;

impl NotificationService {
    /// Dispatch incident alerts to enabled channels (best-effort, non-blocking errors logged).
    pub async fn notify_incidents(db: &DbPool, incidents: &[Incident]) -> Result<()> {
        if incidents.is_empty() {
            return Ok(());
        }

        let rows = sqlx::query_as::<_, ChannelRow>(
            "SELECT name, channel_type, config, events FROM notification_channels WHERE enabled = 1",
        )
        .fetch_all(db)
        .await?;

        let client = Client::new();
        let summary: Vec<_> = incidents
            .iter()
            .map(|i| {
                json!({
                    "id": i.id,
                    "type": i.incident_type,
                    "severity": i.severity,
                    "title": i.title,
                })
            })
            .collect();

        for row in rows {
            let events: Vec<String> = serde_json::from_str(&row.events).unwrap_or_default();
            if !events.iter().any(|e| e == "incident") {
                continue;
            }
            let config: serde_json::Value = serde_json::from_str(&row.config).unwrap_or(json!({}));
            let webhook_url = config
                .get("webhook_url")
                .and_then(|v| v.as_str())
                .map(String::from);

            let Some(url) = webhook_url else {
                warn!("Channel {} missing webhook_url", row.name);
                continue;
            };

            let body = match row.channel_type.as_str() {
                "slack" => json!({
                    "text": format!(
                        "Ragnarok: {} active incident(s)\n{}",
                        incidents.len(),
                        incidents
                            .iter()
                            .map(|i| format!("• [{}] {}", i.severity, i.title))
                            .collect::<Vec<_>>()
                            .join("\n")
                    )
                }),
                "pagerduty" => {
                    let routing_key = config
                        .get("routing_key")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    json!({
                        "routing_key": routing_key,
                        "event_action": "trigger",
                        "payload": {
                            "summary": format!("Ragnarok: {} incident(s)", incidents.len()),
                            "severity": if incidents.iter().any(|i| i.severity == "critical") { "critical" } else { "warning" },
                            "source": "ragnarok",
                            "custom_details": { "incidents": summary },
                        }
                    })
                },
                "email" => json!({
                    "subject": format!("Ragnarok: {} incident(s)", incidents.len()),
                    "body": incidents.iter().map(|i| format!("[{}] {}", i.severity, i.title)).collect::<Vec<_>>().join("\n"),
                    "to": config.get("to").and_then(|v| v.as_str()).unwrap_or(""),
                }),
                _ => json!({
                    "source": "ragnarok",
                    "event": "incident",
                    "incidents": summary,
                }),
            };

            let post_url = if row.channel_type == "pagerduty" {
                "https://events.pagerduty.com/v2/enqueue".to_string()
            } else {
                url.clone()
            };

            match client.post(&post_url).json(&body).send().await {
                Ok(res) if res.status().is_success() => {
                    info!("Notification sent to {}", row.name);
                }
                Ok(res) => {
                    warn!("Notification {} failed: HTTP {}", row.name, res.status());
                }
                Err(e) => warn!("Notification {} error: {}", row.name, e),
            }
        }

        Ok(())
    }

    pub async fn send_test(db: &DbPool, channel_id: &str) -> Result<()> {
        let row = sqlx::query_as::<_, ChannelRow>(
            "SELECT name, channel_type, config, events FROM notification_channels WHERE id = ? AND enabled = 1",
        )
        .bind(channel_id)
        .fetch_optional(db)
        .await?;

        let Some(row) = row else {
            return Err(crate::error::AppError::NotFound(format!(
                "Channel '{}' not found",
                channel_id
            )));
        };

        let config: serde_json::Value = serde_json::from_str(&row.config).unwrap_or(json!({}));
        let url = config
            .get("webhook_url")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                crate::error::AppError::ValidationError("webhook_url required in config".into())
            })?;

        let body = json!({
            "text": "Ragnarok test notification — channel is configured correctly.",
            "source": "ragnarok",
            "event": "test",
        });

        let client = Client::new();
        let res = client.post(url).json(&body).send().await.map_err(|e| {
            crate::error::AppError::Internal(format!("Webhook request failed: {}", e))
        })?;

        if !res.status().is_success() {
            return Err(crate::error::AppError::Internal(format!(
                "Webhook returned HTTP {}",
                res.status()
            )));
        }
        Ok(())
    }
}
