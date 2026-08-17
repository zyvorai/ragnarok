// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Build incident correlation graphs.

use crate::error::Result;
use crate::intelligence::types::{IncidentGraph, IncidentGraphEdge, IncidentGraphNode};
use crate::services::incident_service::{Incident, IncidentService};
use std::sync::Arc;

pub struct IncidentGraphBuilder;

impl IncidentGraphBuilder {
    pub fn build(incident: &Incident) -> IncidentGraph {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        let incident_node_id = format!("incident:{}", incident.id);
        nodes.push(IncidentGraphNode {
            id: incident_node_id.clone(),
            kind: "incident".to_string(),
            label: incident.title.clone(),
            metadata: serde_json::json!({
                "severity": incident.severity,
                "type": incident.incident_type,
            }),
        });

        for vm in &incident.affected_vms {
            let vm_id = format!("vm:{}", vm);
            nodes.push(IncidentGraphNode {
                id: vm_id.clone(),
                kind: "vm".to_string(),
                label: vm.clone(),
                metadata: serde_json::json!({}),
            });
            edges.push(IncidentGraphEdge {
                from: incident_node_id.clone(),
                to: vm_id,
                relation: "affects".to_string(),
            });
        }

        for node in &incident.affected_nodes {
            let node_id = format!("node:{}", node);
            nodes.push(IncidentGraphNode {
                id: node_id.clone(),
                kind: "node".to_string(),
                label: node.clone(),
                metadata: serde_json::json!({}),
            });
            edges.push(IncidentGraphEdge {
                from: incident_node_id.clone(),
                to: node_id,
                relation: "affects".to_string(),
            });
        }

        let mut prev_event_id: Option<String> = None;
        for (i, ev) in incident.events.iter().enumerate() {
            let ev_id = format!("event:{}", i);
            nodes.push(IncidentGraphNode {
                id: ev_id.clone(),
                kind: "event".to_string(),
                label: ev.message.chars().take(80).collect(),
                metadata: serde_json::json!({
                    "source": ev.source,
                    "timestamp": ev.timestamp,
                }),
            });
            edges.push(IncidentGraphEdge {
                from: incident_node_id.clone(),
                to: ev_id.clone(),
                relation: "correlated_with".to_string(),
            });
            if let Some(prev) = prev_event_id {
                edges.push(IncidentGraphEdge {
                    from: prev,
                    to: ev_id.clone(),
                    relation: "preceded_by".to_string(),
                });
            }
            prev_event_id = Some(ev_id);
        }

        IncidentGraph {
            incident_id: incident.id.clone(),
            nodes,
            edges,
        }
    }

    pub async fn build_for_id(
        incident_service: &IncidentService,
        cluster_id: Option<&str>,
        scope: crate::namespace_scope::NamespaceScope,
        incident_id: &str,
    ) -> Result<Option<IncidentGraph>> {
        let report = incident_service.detect_incidents(cluster_id, scope).await?;
        let incident = report
            .active_incidents
            .into_iter()
            .find(|i| i.id == incident_id);
        Ok(incident.map(|i| Self::build(&i)))
    }
}

pub async fn load_or_build_graph(
    db: &crate::db::DbPool,
    incident_service: &IncidentService,
    cluster_id: Option<&str>,
    scope: crate::namespace_scope::NamespaceScope,
    incident_id: &str,
) -> Result<IncidentGraph> {
    #[derive(sqlx::FromRow)]
    struct Row {
        graph_json: String,
    }

    if let Ok(row) = sqlx::query_as::<_, Row>(
        "SELECT graph_json FROM incident_graph_snapshots WHERE incident_id = ?",
    )
    .bind(incident_id)
    .fetch_optional(db)
    .await
    {
        if let Some(r) = row {
            if let Ok(graph) = serde_json::from_str::<IncidentGraph>(&r.graph_json) {
                return Ok(graph);
            }
        }
    }

    let graph =
        IncidentGraphBuilder::build_for_id(incident_service, cluster_id, scope, incident_id)
            .await?
            .ok_or_else(|| {
                crate::error::AppError::NotFound(format!("Incident {} not found", incident_id))
            })?;

    let json = serde_json::to_string(&graph).unwrap_or_default();
    let _ = sqlx::query(
        "INSERT INTO incident_graph_snapshots (incident_id, graph_json, created_at) VALUES (?, ?, datetime('now'))
         ON CONFLICT(incident_id) DO UPDATE SET graph_json = excluded.graph_json",
    )
    .bind(incident_id)
    .bind(&json)
    .execute(db)
    .await;

    Ok(graph)
}
