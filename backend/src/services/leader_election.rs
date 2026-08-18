// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Kubernetes Lease-based leader election for background workers.
//! Outside a cluster (`Client::try_default` fails), every replica acts as leader.

use chrono::Utc;
use k8s_openapi::api::coordination::v1::Lease;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::MicroTime;
use kube::{
    api::{Api, Patch, PatchParams},
    Client,
};

const LEASE_DURATION_SECS: i64 = 30;

#[derive(Clone)]
pub struct LeaderElector {
    client: Option<Client>,
    namespace: String,
    lease_name: String,
    holder: String,
}

impl LeaderElector {
    pub async fn new(lease_name: &str) -> Self {
        let client =
            match tokio::time::timeout(std::time::Duration::from_secs(15), Client::try_default())
                .await
            {
                Ok(Ok(c)) => Some(c),
                _ => None,
            };
        let namespace = std::env::var("POD_NAMESPACE")
            .or_else(|_| std::env::var("RAGNAROK_NAMESPACE"))
            .unwrap_or_else(|_| "ragnarok".to_string());
        let holder = std::env::var("HOSTNAME").unwrap_or_else(|_| uuid::Uuid::new_v4().to_string());
        if client.is_some() {
            tracing::info!(
                lease = lease_name,
                %namespace,
                %holder,
                "Leader election enabled (in-cluster)"
            );
        }
        Self {
            client,
            namespace,
            lease_name: lease_name.to_string(),
            holder,
        }
    }

    /// Returns true when this process should run singleton background work.
    pub async fn is_leader(&self) -> bool {
        let Some(client) = &self.client else {
            return true;
        };

        let leases: Api<Lease> = Api::namespaced(client.clone(), &self.namespace);
        let now = Utc::now();
        let renew = MicroTime(crate::kube::jiff_compat::chrono_to_jiff(now));
        let lease = match leases.get(&self.lease_name).await {
            Ok(l) => l,
            Err(kube::Error::Api(e)) if e.code == 404 => {
                let body = serde_json::json!({
                    "apiVersion": "coordination.k8s.io/v1",
                    "kind": "Lease",
                    "metadata": { "name": self.lease_name },
                    "spec": {
                        "holderIdentity": self.holder,
                        "leaseDurationSeconds": LEASE_DURATION_SECS,
                        "acquireTime": renew,
                        "renewTime": renew,
                    }
                });
                if leases
                    .create(&Default::default(), &serde_json::from_value(body).unwrap())
                    .await
                    .is_ok()
                {
                    return true;
                }
                return false;
            }
            Err(e) => {
                tracing::warn!("Leader lease get failed: {}", e);
                return false;
            }
        };

        let spec = lease.spec.as_ref();
        let holder = spec.and_then(|s| s.holder_identity.clone());
        let renew_time = spec.and_then(|s| s.renew_time.clone());
        let duration = spec
            .and_then(|s| s.lease_duration_seconds)
            .unwrap_or(LEASE_DURATION_SECS as i32) as i64;

        let expired = match renew_time {
            Some(rt) => {
                let elapsed =
                    now.signed_duration_since(crate::kube::jiff_compat::jiff_to_chrono(&rt.0));
                elapsed.num_seconds() >= duration
            }
            None => true,
        };

        if holder.as_deref() == Some(self.holder.as_str()) || expired || holder.is_none() {
            let patch = serde_json::json!({
                "spec": {
                    "holderIdentity": self.holder,
                    "leaseDurationSeconds": LEASE_DURATION_SECS,
                    "renewTime": renew,
                }
            });
            return leases
                .patch(
                    &self.lease_name,
                    &PatchParams::apply("ragnarok").force(),
                    &Patch::Apply(&patch),
                )
                .await
                .map(|_| true)
                .unwrap_or(false);
        }

        false
    }
}
