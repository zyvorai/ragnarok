// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use std::sync::Arc;

use chrono::{DateTime, Utc};
use k8s_openapi::api::core::v1::Event;
use kube::api::ListParams;
use kube::{Api, Client};
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::services::cluster_kube::ClusterKube;
use crate::services::cluster_manager::ClusterManager;

/// Lightweight representation of a K8s Event for API responses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct K8sEvent {
    pub name: String,
    pub kind: Option<String>,
    pub reason: Option<String>,
    pub message: Option<String>,
    pub event_type: Option<String>,
    pub source_component: Option<String>,
    pub involved_object_name: String,
    pub involved_object_kind: String,
    pub count: Option<i32>,
    pub first_timestamp: Option<DateTime<Utc>>,
    pub last_timestamp: Option<DateTime<Utc>>,
}

impl From<Event> for K8sEvent {
    fn from(e: Event) -> Self {
        let obj = &e.involved_object;
        K8sEvent {
            name: e.metadata.name.unwrap_or_default(),
            kind: e.type_.clone(),
            reason: e.reason.clone(),
            message: e.message.clone(),
            event_type: e.type_,
            source_component: e.source.and_then(|s| s.component),
            involved_object_name: obj.name.clone().unwrap_or_default(),
            involved_object_kind: obj.kind.clone().unwrap_or_default(),
            count: e.count,
            first_timestamp: e
                .first_timestamp
                .map(|t| crate::kube::jiff_compat::jiff_to_chrono(&t.0)),
            last_timestamp: e
                .last_timestamp
                .map(|t| crate::kube::jiff_compat::jiff_to_chrono(&t.0)),
        }
    }
}

pub struct EventService {
    kube: ClusterKube,
}

impl EventService {
    pub fn new(clusters: Arc<ClusterManager>) -> Self {
        Self {
            kube: ClusterKube::new(clusters),
        }
    }

    /// Get events related to a specific resource by name
    pub async fn get_vm_events(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        name: &str,
    ) -> Result<Vec<K8sEvent>> {
        let client = self.kube.client(cluster_id).await?;
        Self::list_vm_events(client, namespace, name).await
    }

    /// Get all events in a namespace, optionally filtered by involved object kind
    pub async fn get_namespace_events(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        involved_kind: Option<&str>,
    ) -> Result<Vec<K8sEvent>> {
        let client = self.kube.client(cluster_id).await?;
        let api: Api<Event> = Api::namespaced(client, namespace);
        let lp = match involved_kind {
            Some(kind) => {
                crate::routes::validate_selector_value(kind, "Event kind")?;
                ListParams::default().fields(&format!("involvedObject.kind={}", kind))
            }
            None => ListParams::default(),
        };
        let events = api.list(&lp).await?;

        let mut result: Vec<K8sEvent> = events.items.into_iter().map(K8sEvent::from).collect();
        result.sort_by_key(|e| std::cmp::Reverse(e.last_timestamp));
        result.truncate(100);
        Ok(result)
    }

    /// Get events for a specific pod
    pub async fn get_pod_events(
        &self,
        cluster_id: Option<&str>,
        namespace: &str,
        pod_name: &str,
    ) -> Result<Vec<K8sEvent>> {
        crate::routes::validate_selector_value(pod_name, "Pod name")?;
        let client = self.kube.client(cluster_id).await?;
        let api: Api<Event> = Api::namespaced(client, namespace);
        let lp = ListParams::default().fields(&format!(
            "involvedObject.name={},involvedObject.kind=Pod",
            pod_name
        ));
        let events = api.list(&lp).await?;

        let mut result: Vec<K8sEvent> = events.items.into_iter().map(K8sEvent::from).collect();
        result.sort_by_key(|e| std::cmp::Reverse(e.last_timestamp));
        Ok(result)
    }

    /// Get events for a specific node
    pub async fn get_node_events(
        &self,
        cluster_id: Option<&str>,
        node_name: &str,
    ) -> Result<Vec<K8sEvent>> {
        crate::routes::validate_selector_value(node_name, "Node name")?;
        let client = self.kube.client(cluster_id).await?;
        let api: Api<Event> = Api::all(client);
        let lp = ListParams::default().fields(&format!(
            "involvedObject.name={},involvedObject.kind=Node",
            node_name
        ));
        let events = api.list(&lp).await?;

        let mut result: Vec<K8sEvent> = events.items.into_iter().map(K8sEvent::from).collect();
        result.sort_by_key(|e| std::cmp::Reverse(e.last_timestamp));
        result.truncate(50);
        Ok(result)
    }

    async fn list_vm_events(client: Client, namespace: &str, name: &str) -> Result<Vec<K8sEvent>> {
        crate::routes::validate_selector_value(name, "Resource name")?;
        let api: Api<Event> = Api::namespaced(client, namespace);
        let lp = ListParams::default().fields(&format!("involvedObject.name={}", name));
        let events = api.list(&lp).await?;

        let mut result: Vec<K8sEvent> = events.items.into_iter().map(K8sEvent::from).collect();
        result.sort_by_key(|e| std::cmp::Reverse(e.last_timestamp));
        Ok(result)
    }
}
