// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

import type { Route } from "@playwright/test";

function envelope<T>(data: T) {
  return { success: true, data };
}

const kataTemplates = [
  {
    id: "sev-snp",
    name: "SEV-SNP confidential sandbox",
    description: "Kata sev-snp template",
    tee: "sev-snp",
    runtimePoolRef: "pool-standard-confidential-snp",
    runtimeClass: "kata-clh-snp",
    gpuCount: 0,
    image: "busybox:1.36",
    containers: [],
    annotations: {},
    command: ["sleep", "3600"],
  },
];

/** Returns true when the confidential route was fulfilled. */
export async function fulfillConfidentialRoute(route: Route): Promise<boolean> {
  const url = route.request().url();
  if (!url.includes("/api/v1/confidential/")) {
    return false;
  }

  const method = route.request().method();

  if (url.includes("/kata/templates")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(envelope(kataTemplates)),
    });
    return true;
  }

  if (url.includes("/kata/init-data/validate") && method === "POST") {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(
        envelope({
          valid: true,
          violations: [],
          annotations: {
            "io.katacontainers.config.agent.policy_hash": "sha256:e2e",
          },
          policyHash: "sha256:e2e",
          initDataPreview: '{"kind":"kata-init-data"}',
        }),
      ),
    });
    return true;
  }

  if (url.includes("/kata/inventory")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(
        envelope({ kataPods: [], runtimeClasses: [], totalPods: 0 }),
      ),
    });
    return true;
  }

  if (url.includes("/kata/preflight")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(
        envelope({
          canRunKata: true,
          runtimeClassesReady: 1,
          cocoInstalled: true,
          notes: [],
        }),
      ),
    });
    return true;
  }

  if (url.includes("/kata/catalog")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(
        envelope({
          version: "3.x",
          docsUrl: "https://kata-containers.github.io/kata-containers/",
          shim: { multiContainerPerVm: true },
          hypervisors: [],
          storage: [],
          networking: [],
          confidential: [],
          kubernetes: {},
          utilities: [],
        }),
      ),
    });
    return true;
  }

  if (url.includes("/platform/summary")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(
        envelope({
          phase: "Operational",
          poolsTotal: 1,
          poolsReady: 1,
          trustDomains: 0,
          auditEvents: 0,
          spireReady: false,
          sovereignActive: false,
          fabricStatus: "ready",
          compositeLinked: false,
          notes: [],
        }),
      ),
    });
    return true;
  }

  if (url.includes("/fabric/readiness")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(
        envelope({
          coco: { status: "ready", hint: "CoCo operator installed" },
          spire: { enabled: false, agentReachable: false, status: "optional" },
          aether: { compositeLinked: false },
          runtimePools: { total: 1, ready: 1, status: "ready" },
          runtimeClasses: {
            probed: [{ name: "kata-clh-snp", present: true }],
            ready: 1,
            status: "ready",
          },
        }),
      ),
    });
    return true;
  }

  if (url.includes("/sovereign/status")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(
        envelope({
          offline_attestation: false,
          air_gap_active: false,
          region_enforcement: false,
          audit_export_available: false,
        }),
      ),
    });
    return true;
  }

  if (url.includes("/images")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(envelope([])),
    });
    return true;
  }

  if (url.includes("/firmware-inventory")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(envelope({ nodes: [] })),
    });
    return true;
  }

  if (url.includes("/governance/confidential-audit") || url.includes("confidential-audit")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(envelope([])),
    });
    return true;
  }

  if (url.includes("/capabilities")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(
        envelope({
          host: {
            sev_device: true,
            sev_snp: true,
            tdx: false,
            notes: [],
          },
          clusters: [],
          supported_runtime_classes: ["kata-clh-snp"],
          attestationMode: "policy-only",
          schedulerWebhook: { enabled: false },
        }),
      ),
    });
    return true;
  }

  if (url.includes("/trust-scores")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(envelope([])),
    });
    return true;
  }

  if (url.includes("/runtime-pools")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(envelope([])),
    });
    return true;
  }

  if (url.includes("/composite/status")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(
        envelope({
          ragnarok_version: "e2e",
          aether_url_configured: false,
          aether_reachable: false,
          shared_data_dir: "/data",
          sovereign: { offline_attestation: false },
        }),
      ),
    });
    return true;
  }

  if (url.includes("/spire/status")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(
        envelope({
          enabled: false,
          agent_socket: "/run/spire/sockets/agent.sock",
          agent_reachable: false,
          trust_domain: "ragnarok.local",
          federation_enabled: false,
          notes: [],
        }),
      ),
    });
    return true;
  }

  if (url.includes("/gpu-quota")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(
        envelope({
          gpuPoolWorkloads: 0,
          maxGpuConfidentialPods: 8,
          atLimit: false,
        }),
      ),
    });
    return true;
  }

  if (url.includes("/trust/quarantine")) {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(envelope([])),
    });
    return true;
  }

  await route.fulfill({
    status: 200,
    contentType: "application/json",
    body: JSON.stringify(envelope({})),
  });
  return true;
}
