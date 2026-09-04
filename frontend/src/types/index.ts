// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

// SSE real-time event types
export type SseEvent =
  | { type: "VmStateChanged"; vm_name: string; namespace: string; new_status: string }
  | { type: "MigrationProgress"; migration_name: string; progress_percent: number }
  | { type: "IncidentDetected"; incident_id: string; title: string; severity: string }
  | { type: "AuditAction"; action: string; resource: string; username: string };

export type VmStatus =
  | "running"
  | "stopped"
  | "paused"
  | "starting"
  | "stopping"
  | "failed"
  | "unknown";

export interface VirtualMachine {
  id: string;
  name: string;
  namespace: string;
  status: VmStatus;
  cpu: number;
  memory: string;
  disk: string;
  ip_address?: string;
  node?: string;
  image: string;
  created_at: string;
  updated_at: string;
  state_intelligence?: StateIntelligence;
  confidential?: ConfidentialVmSpec;
  attestation_state?: "notrequired" | "pending" | "passed" | "failed";
  /** Only present in the create-VM response when no password was supplied and none was
   * generated for this VM at request time — shown once, never returned on later reads. */
  generated_root_password?: string;
  /** Only present in the create-VM response when the VM itself succeeded but a non-fatal
   * follow-up step (security group attach, exposure provisioning) failed. */
  warnings?: string[];
}

export interface AttestationStatus {
  vm_id: string;
  last_verdict: "pass" | "fail" | "pending";
  baseline_digest?: string;
  drift: boolean;
  updated_at: string;
}

export interface ExplainReport {
  vm_id: string;
  verdict: "pass" | "fail" | "pending";
  summary: string;
  failure_reasons: { code: string; message: string; severity: string }[];
}

export type TrustRiskLevel = "low" | "medium" | "high" | "critical";

export interface NetworkTrustScore {
  workload: string;
  attestation_score: number;
  network_policy_score: number;
  firmware_exposure_score: number;
  side_channel_score?: number;
  side_channel_summary?: string;
  composite: number;
  risk_level?: TrustRiskLevel;
  risk_summary?: string;
  spiffe_id?: string;
}

export interface RuntimePoolSpec {
  name: string;
  displayName: string;
  tee: string;
  runtimeClass: string;
  workloadKind: string;
  region?: string;
  tenantRefs: string[];
  gpu: boolean;
  firmwarePolicy: string;
  securityProfiles: string[];
  nodeSelector: Record<string, string>;
}

export interface RuntimePoolStatus {
  phase: string;
  nodeCount: number;
  readyNodes: number;
  message?: string;
  nodes: { name: string; ready: boolean }[];
}

export interface RuntimePoolEntry {
  spec: RuntimePoolSpec;
  status: RuntimePoolStatus;
  source: string;
}

export interface SecurityProfileInfo {
  id: string;
  defaultPool: string;
  description: string;
}

export interface FabricReadiness {
  coco: { status: string; hint: string; namespaceExists?: boolean };
  spire: { enabled: boolean; agentReachable: boolean; status: string };
  axiom: { compositeLinked: boolean };
  runtimePools: { total: number; ready: number; status: string };
  runtimeClasses?: {
    probed: { name: string; present: boolean; handler?: string }[];
    ready: number;
    status: string;
  };
}

export interface PlatformSummary {
  phase: string;
  poolsTotal: number;
  poolsReady: number;
  trustDomains: number;
  auditEvents: number;
  spireReady: boolean;
  sovereignActive: boolean;
  fabricStatus: string;
  compositeLinked: boolean;
  notes: string[];
}

export interface TrustPolicyValidation {
  valid: boolean;
  violations: string[];
  policy: { require?: string[] };
}

export interface PhaseEntry {
  id: number;
  name: string;
  theme: string;
  status: "shipped" | "scaffold" | "planned";
  apiPath?: string;
  summary: string;
}

export interface PhaseCatalog {
  fromPhase: number;
  toPhase: number;
  shipped: number;
  scaffold: number;
  planned: number;
  phases: PhaseEntry[];
}

export interface ComplianceReport {
  score: number;
  grade: string;
  controlsPassed: number;
  controlsTotal: number;
  findings: string[];
  recommendations: string[];
}

export interface DrAutomationStatus {
  veleroInstalled: boolean;
  backupCount: number;
  scheduleCount: number;
  restoreCount: number;
  automationReady: boolean;
  notes: string[];
}

export interface TemplateMarketplace {
  total: number;
  community: number;
  tenant: number;
  listings: { id: string; name: string; source: string; confidential: boolean; description: string }[];
}

export interface PluginMarketplace {
  total: number;
  curated: number;
  registered: number;
  listings: { id: string; name: string; source: string; verified: boolean; description: string }[];
}

export interface CloudConnectorInventory {
  provider: string;
  enabled: boolean;
  region: string | null;
  instances: { id: string; name: string; instanceType: string; state: string; region: string }[];
  syncState: string;
  hint: string;
}

export interface MulticloudControlPlane {
  kubevirtVms: number;
  cloudInstances: number;
  unifiedTotal: number;
  providers: CloudConnectorInventory[];
  status: string;
}

export interface MigrationPlan {
  source: string;
  target: string;
  steps: string[];
  estimatedDowntimeMinutes: number;
  advisory: string;
}

export interface MirroringManifest {
  format: string;
  namespace: string;
  manifest: string;
  notes: string[];
}

export interface LoadBalancerPoolAdvice {
  metallbDetected: boolean;
  ingressClasses: string[];
  recommendations: string[];
}

export interface LatencyMap {
  regions: { region: string; peer: string; latencyMs: number }[];
  recommendation: string;
}

export interface CommunityTemplateRow {
  id: string;
  name: string;
  description: string;
  publisher: string;
  confidential: boolean;
  publishedAt: string;
}

export interface PluginRatingSummary {
  pluginId: string;
  averageRating: number;
  ratingCount: number;
  reviews: { username: string; rating: number; review: string; createdAt: string }[];
}

export interface HipaaPack {
  score: number;
  controlsPassed: number;
  controlsTotal: number;
  gaps: string[];
  recommendations: string[];
}

export interface AdvancedEcosystemSnapshot {
  fromPhase: number;
  toPhase: number;
  security: Record<string, unknown>;
  ai: Record<string, unknown>;
  edge: Record<string, unknown>;
  sovereign: Record<string, unknown>;
  observability: Record<string, unknown>;
  governance: Record<string, unknown>;
  operations: Record<string, unknown>;
  confidential: Record<string, unknown>;
}

export interface CapacityReservationRow {
  id: string;
  namespace: string;
  cpuCores: number;
  memoryGi: number;
  ttlHours: number;
  status: string;
  reservedBy: string;
  createdAt: string;
}

export interface FleetEcosystemSnapshot {
  fromPhase: number;
  toPhase: number;
  deploy: Record<string, unknown>;
  security: Record<string, unknown>;
  ai: Record<string, unknown>;
  edge: Record<string, unknown>;
  sovereign: Record<string, unknown>;
  operations: Record<string, unknown>;
  observability: Record<string, unknown>;
  finops: Record<string, unknown>;
  confidential: Record<string, unknown>;
  developer: Record<string, unknown>;
}

export interface FeatureFlagRow {
  id: string;
  key: string;
  enabled: boolean;
  description: string;
  updatedAt: string;
}

export interface BudgetAlertRow {
  id: string;
  scope: string;
  thresholdUsd: number;
  createdBy: string;
  createdAt: string;
}

export interface HorizonEcosystemSnapshot {
  fromPhase: number;
  toPhase: number;
  multicluster: Record<string, unknown>;
  intelligence: Record<string, unknown>;
  confidential: Record<string, unknown>;
  compliance: Record<string, unknown>;
  hardware: Record<string, unknown>;
  edge: Record<string, unknown>;
  finops: Record<string, unknown>;
  reliability: Record<string, unknown>;
  recovery: Record<string, unknown>;
}

export interface ComplianceExportRow {
  id: string;
  framework: string;
  status: string;
  requestedBy: string;
  createdAt: string;
}

export interface V3Snapshot {
  fromPhase: number;
  toPhase: number;
  total: number;
  themes: { theme: string; count: number; from?: number; to?: number }[];
}

export interface V3PhasePayload {
  id: number;
  name: string;
  theme: string;
  status: string;
  version: string;
  advisory: string;
}

export interface KataHypervisor {
  id: string;
  name: string;
  language: string;
  architectures: string[];
  criCompatibility: string;
  virtioFs: boolean;
  vfio: boolean;
  hotplug: boolean;
  recommendedFor: string[];
  ragnarokStatus: string;
}

export interface KataCatalog {
  version: string;
  docsUrl: string;
  shim: {
    architecture: string;
    protocol: string;
    ociCompatible: boolean;
    criCompatible: boolean;
    multiContainerPerVm: boolean;
  };
  hypervisors: KataHypervisor[];
  storage: { id: string; name: string; description: string; ragnarokStatus: string }[];
  networking: { id: string; name: string; description: string; ragnarokStatus: string }[];
  confidential: {
    runtimeClass: string;
    tee: string;
    gpu: boolean;
    handler: string;
    ragnarokPool?: string;
  }[];
  kubernetes: {
    runtimeClass: boolean;
    sandboxAnnotation: string;
    containerAnnotation: string;
    podAnnotationsPrefix: string;
  };
  utilities: string[];
}

export interface KataPodRow {
  name: string;
  namespace: string;
  phase: string;
  runtimeClass?: string;
  pool?: string;
  node?: string;
}

export interface KataInventory {
  runtimeClasses: { name: string; present: boolean; handler?: string }[];
  runtimeClassesReady: number;
  kataPods: KataPodRow[];
  cocoNamespaceExists: boolean;
  nestedVirtHint: string;
}

export interface KataPreflight {
  canRunKata: boolean;
  kvmAvailable: boolean;
  cocoInstalled: boolean;
  runtimeClassesReady: number;
  notes: string[];
}

export interface KataWorkloadTemplate {
  id: string;
  name: string;
  description: string;
  tee: string;
  runtimePoolRef: string;
  runtimeClass: string;
  gpuCount: number;
  image: string;
  containers: { name: string; image: string; command?: string[] }[];
  annotations: Record<string, string>;
  command: string[];
}

export interface GpuQuotaUsage {
  namespace: string;
  gpuPoolWorkloads: number;
  maxGpuConfidentialPods?: number;
  maxSnpVms?: number;
  maxConfidentialVcpu?: number;
  atLimit: boolean;
}

export interface QuarantineRecord {
  vm_id: string;
  action: string;
  reason: string;
  enforced_at: string;
}

export interface FeatureStatus {
  feature: string;
  status: string;
  message: string;
}

// FluxVM disposable VMs — a parallel workload type, not Pod/CRI-native
// like Kata above. A DisposableVm CR maps directly to a raw VM process on
// the node named `node`, driven by a per-node fluxvm-kube operator.
export interface FluxVmVm {
  name: string;
  namespace: string;
  node: string;
  backend: string;
  image: string;
  vcpus: number;
  memoryMib: number;
  diskSizeGib?: number;
  networkMode: string;
  storage: string;
  ttlSeconds?: number;
  phase: string;
  vmId?: string;
  error?: string;
  createdAt?: string;
}

export interface FluxVmNodeInfo {
  name: string;
  ready: boolean;
  labels: Record<string, string>;
}

export interface TrustDomain {
  id: string;
  name: string;
  description: string;
  allowedPools: string[];
  namespaceBindings: string[];
  spiffeTrustDomain?: string;
  createdAt: string;
}

export interface ConfidentialAuditEvent {
  id: string;
  eventType: string;
  actor: string;
  resourceType: string;
  resourceId: string;
  detail: string;
  createdAt: string;
}

export interface AttestGatedSecretStatus {
  secret_name: string;
  state: string;
  provider: string;
  expires_at?: string;
  k8s_secret_name?: string;
}

export interface TeeCapabilities {
  host: {
    sev_device: boolean;
    sev_snp: boolean;
    tdx: boolean;
    dev_sev_path?: string;
    notes: string[];
  };
  clusters: {
    cluster: string;
    nodes_with_snp: number;
    nodes_with_tdx: number;
    total_nodes: number;
    labels: string[];
  }[];
  supported_runtime_classes?: string[];
  attestationMode?: string;
  schedulerWebhook?: {
    tlsListener?: boolean;
    enforcementHint?: boolean;
    namespaceLabel?: string;
  };
}

export interface FirmwareNodeEntry {
  node: string;
  sevSnp: boolean;
  tdx: boolean;
  gpu: boolean;
  firmwareVersion?: string;
  microcodeVersion?: string;
  measuredBootHint?: string;
  kubevirtTee?: string;
}

export interface FirmwareInventory {
  nodes: FirmwareNodeEntry[];
  totalNodes: number;
  snpNodes: number;
  tdxNodes: number;
}

export interface SovereignConfig {
  byok_signing_key?: string;
  offline_attestation: boolean;
  embedded_cert_bundle?: string;
  region_lock?: string;
  air_gap_active?: boolean;
  region_enforcement?: boolean;
  audit_export_available?: boolean;
  federation_air_gap?: boolean;
}

export interface MeasuredImageManifest {
  name: string;
  image_hash: string;
  launch_digest?: string;
  signing_key_id: string;
  signed_at: string;
}

export interface CompositeStatus {
  ragnarok_version: string;
  axiom_url_configured: boolean;
  axiom_reachable: boolean;
  axiom_dashboard_url?: string;
  shared_data_dir: string;
  sovereign: SovereignConfig;
  spire?: {
    enabled: boolean;
    federation_ready: boolean;
    federation_state: string;
  };
}

export interface TrustEvaluateResult {
  vm_id: string;
  composite: number;
  side_channel_score?: number;
  action: "allow" | "advisory_quarantine" | "advisory_revoke";
  summary: string;
  spiffe_id?: string;
  label: string;
  evidence: string[];
}

export interface TrustEnforceResult {
  evaluation: TrustEvaluateResult;
  enforced: boolean;
  quarantined: boolean;
  secrets_revoked: number;
  message: string;
}

export interface SpireStatus {
  enabled: boolean;
  agent_socket: string;
  agent_reachable: boolean;
  trust_domain: string;
  federation_enabled: boolean;
  federation_state?: string;
  federation_bundle_path?: string;
  federation_bundle_valid?: boolean;
  federation_peers?: string[];
  federation_ready?: boolean;
  notes: string[];
}

export interface QuarantineRecord {
  vm_id: string;
  action: string;
  reason: string;
  enforced_at: string;
}

export interface PreflightResult {
  vm_id: string;
  ready: boolean;
  checks: { name: string; passed: boolean; detail: string }[];
}

export interface PaginationParams {
  page?: number;
  per_page?: number;
  /** VM list only today (backend/src/routes/vms.rs) -- harmless no-op
   * query param on endpoints that don't read it. */
  search?: string;
}

export interface PaginatedResponse<T> {
  items: T[];
  total: number;
  page: number;
  per_page: number;
  total_pages: number;
}

export type VmListResponse = PaginatedResponse<VirtualMachine>;

export interface CreateVmRequest {
  name: string;
  namespace?: string;
  cpu: number;
  memory: string;
  disk: string;
  image: string;
  network?: string;
  auto_start?: boolean;
  source_type?: "container_disk" | "pvc" | "datavolume" | "url";
  pvc_name?: string;
  datavolume_name?: string;
  source_url?: string;
  ssh_keys?: string[];
  /** IDs of the caller's saved keyring entries (see `SshKey`); resolved server-side and
   * merged with `ssh_keys`. */
  ssh_key_ids?: string[];
  /** Per-VM root password (overrides server env default when set). */
  initial_root_password?: string;
  /** When true (default), userdata is stored in a Secret (`userdata` key). */
  cloud_init_use_secret?: boolean;
  /** When set, the API loads the template and applies CPU, memory, disk, image, network, keys, labels, then creates the VM. */
  template_id?: string;
  /** Merged with template labels; request keys win on collision. */
  labels?: Record<string, unknown>;
  /** Confidential computing (TEE, attestation, vTPM). */
  confidential?: ConfidentialVmSpec;
  /** Tenant-facing profile (sovereign-high, standard-confidential, sandbox). */
  security_profile?: string;
  runtime_pool_ref?: string;
  /** Advanced/opt-in: raw #cloud-config YAML merged into the server-composed document. */
  custom_user_data?: string;
  /** Security group IDs to attach at creation time. */
  security_groups?: string[];
  /** Opt-in external exposure (NodePort or floating IP via MetalLB LoadBalancer). */
  exposure?: VmExposureSpec;
  /** Advanced/decoupled: an additive secondary static address for cloud-init network-config.
   * Not surfaced in the create wizard -- no floating-IP allocator exists yet to drive it. */
  static_network?: StaticNetworkConfig;
}

export interface StaticNetworkConfig {
  address: string;
  prefix_len?: number;
  gateway?: string;
  nameservers?: string[];
  interface?: string;
}

export interface SshKey {
  id: string;
  user_id: string;
  name: string;
  public_key: string;
  created_at: string;
}

export type ConfidentialTee = "sev" | "sev-es" | "sev-snp" | "tdx";

export interface ConfidentialVmSpec {
  apiVersion?: string;
  enabled: boolean;
  tee?: ConfidentialTee;
  attestation?: {
    required?: boolean;
    policy?: "strict" | "standard";
  };
  isolation?: {
    vtpm?: boolean;
    encryptedState?: boolean;
    debugAllowed?: boolean;
  };
  secrets?: {
    releasePolicy?: "attest-gated" | "immediate";
    provider?: "vault" | "kbs" | "aws-kms" | "azure-kv";
  };
  imageDigest?: string;
  regionLock?: string;
}

export interface Network {
  name: string;
  namespace: string;
  network_type: string;
  cidr?: string;
  vlan_id?: number;
}

export interface Volume {
  name: string;
  namespace: string;
  size: string;
  storage_class: string;
  attached_to?: string;
}

export interface VmMetrics {
  vm_id: string;
  cpu_usage_percent: number;
  memory_usage_bytes: number;
  memory_total_bytes: number;
  disk_read_bytes: number;
  disk_write_bytes: number;
  network_rx_bytes: number;
  network_tx_bytes: number;
  timestamp: string;
  is_estimated?: boolean;
}

export interface ClusterMetrics {
  total_vms: number;
  running_vms: number;
  total_cpu_cores: number;
  total_memory_gb: number;
  cpu_usage_percent: number;
  memory_usage_percent: number;
  timestamp: string;
  is_estimated?: boolean;
}

export interface CostReport {
  total_monthly_cost: number;
  total_potential_savings: number;
  cost_per_vm: Array<[string, number]>;
  cost_trends: Array<{ date: string; cost: number; predicted_cost: number }>;
  waste_analysis: {
    idle_vms: string[];
    over_provisioned_vms: string[];
    unused_resources_cost: number;
    optimization_opportunities: string[];
  };
}

export type AnomalySeverity = "critical" | "warning" | "info";

export interface Anomaly {
  vm_name: string;
  anomaly_type: string;
  severity: AnomalySeverity;
  description: string;
  recommended_action: string;
  confidence: number;
}

export interface Recommendation {
  vm_name: string;
  current_cpu: number;
  current_memory: string;
  recommended_cpu: number;
  recommended_memory: string;
  confidence: number;
  reasoning: string;
  potential_savings: number;
}

export interface NlpResponse {
  understood_intent: string;
  parsed_request: CreateVmRequest;
  confidence: number;
  warnings: string[];
  suggested_command: string;
}

export interface StateIntelligence {
  status: string;
  reason: string;
  reason_code: string;
  severity: "info" | "warning" | "critical";
  contributing_factors: ContributingFactor[];
  last_transition?: string;
}

export interface ContributingFactor {
  source: string;
  message: string;
  timestamp?: string;
}

export interface RootCauseAnalysis {
  vm_name: string;
  namespace: string;
  summary: string;
  root_cause?: string;
  confidence: number;
  event_chain: EventChainItem[];
  pod_diagnosis?: PodDiagnosis;
  node_diagnosis?: NodeDiagnosis;
  storage_diagnosis?: StorageDiagnosis;
  recommendations: string[];
}

export interface EventChainItem {
  timestamp?: string;
  event_type: string;
  reason: string;
  message: string;
  source: string;
}

export interface PodDiagnosis {
  pod_name: string;
  phase: string;
  container_statuses: ContainerDiagnosis[];
  restart_count: number;
  issues: string[];
}

export interface ContainerDiagnosis {
  name: string;
  state: string;
  reason?: string;
  message?: string;
  restart_count: number;
}

export interface NodeDiagnosis {
  node_name: string;
  conditions: NodeConditionInfo[];
  issues: string[];
}

export interface NodeConditionInfo {
  condition_type: string;
  status: string;
  reason?: string;
  message?: string;
}

export interface StorageDiagnosis {
  volumes: VolumeDiagnosis[];
  issues: string[];
}

export interface VolumeDiagnosis {
  name: string;
  status: string;
  storage_class?: string;
  issue?: string;
}

// Topology types
export interface TopologyGraph {
  nodes: TopologyNode[];
  edges: TopologyEdge[];
}

export interface TopologyNode {
  id: string;
  label: string;
  node_type: string;  // "vm", "k8s_node", "pvc", "storageclass", "network", "pod"
  status?: string;
  metadata: Record<string, unknown>;
}

export interface TopologyEdge {
  source: string;
  target: string;
  edge_type: string;
  label?: string;
}

// Migration types
export interface MigrationDetail {
  name: string;
  vmi_name: string;
  namespace: string;
  phase: string;
  source_node?: string;
  target_node?: string;
  start_time?: string;
  end_time?: string;
  completed: boolean;
  failed: boolean;
  progress_percent?: number;
  estimated_eta_seconds?: number;
  data_transferred_bytes?: number;
  bandwidth_bytes_per_sec?: number;
}

export interface MigrationSummary {
  name: string;
  namespace: string;
  vmi_name: string;
  phase: string;
  source_node?: string;
  target_node?: string;
  completed: boolean;
  failed: boolean;
}

// Change tracking types
export interface ChangeHistory {
  vm_name: string;
  namespace: string;
  changes: ChangeRecord[];
}

export interface ChangeRecord {
  timestamp: string;
  changed_by: string;
  action: string;
  diff: FieldDiff[];
}

export interface FieldDiff {
  field: string;
  old_value?: string;
  new_value?: string;
}

export interface DriftReport {
  vm_name: string;
  namespace: string;
  has_drift: boolean;
  drifts: FieldDiff[];
  baseline_set_at?: string;
  baseline_set_by?: string;
}

// Bulk operation types
export interface BulkActionRequest {
  vm_ids: string[];
  action: string;
  force?: boolean;
}

export interface BulkActionResult {
  total: number;
  succeeded: number;
  failed: number;
  results: BulkItemResult[];
}

export interface BulkItemResult {
  vm_id: string;
  success: boolean;
  message: string;
}

// Security types
export interface SecurityReport {
  vm_name: string;
  namespace: string;
  overall_score: number;
  findings: SecurityFinding[];
  checked_at: string;
}

export interface SecurityFinding {
  category: string;
  severity: "critical" | "warning" | "info" | "pass";
  title: string;
  description: string;
  remediation: string;
}

export interface ClusterSecurityReport {
  total_vms: number;
  average_score: number;
  critical_count: number;
  warning_count: number;
  vm_reports: SecurityReport[];
}

// Dev mode types
export interface VmYamlResponse {
  yaml: string;
  name: string;
  namespace: string;
}

export interface VmPodDetails {
  pod_name: string;
  phase: string;
  node?: string;
  start_time?: string;
  containers: Array<{
    name: string;
    ready: boolean;
    restart_count: number;
    image: string;
    started?: boolean;
  }>;
  labels?: Record<string, string>;
  annotations?: Record<string, string>;
}

// Capacity planning types
export interface CapacityForecast {
  cpu_total_cores: number;
  cpu_used_cores: number;
  cpu_usage_percent: number;
  cpu_exhaustion_days?: number;
  memory_total_gb: number;
  memory_used_gb: number;
  memory_usage_percent: number;
  memory_exhaustion_days?: number;
  vm_count: number;
  vm_growth_rate_per_day: number;
  recommendations: string[];
  timestamp: string;
}

// Incident types
export interface IncidentReport {
  active_incidents: Incident[];
  severity: "normal" | "degraded" | "outage";
  affected_vm_count: number;
  total_vm_count: number;
  checked_at: string;
}

export interface Incident {
  id: string;
  incident_type: string;
  title: string;
  description: string;
  severity: "critical" | "warning" | "info";
  affected_vms: string[];
  affected_nodes: string[];
  started_at: string;
  events: IncidentEvent[];
}

export interface IncidentEvent {
  timestamp: string;
  message: string;
  source: string;
}

// Guest agent types
export interface GuestInfo {
  hostname?: string;
  os_name?: string;
  os_version?: string;
  kernel_version?: string;
  timezone?: string;
  agent_connected: boolean;
  filesystems: GuestFilesystem[];
  users: GuestUser[];
  interfaces: GuestInterface[];
}

export interface GuestFilesystem {
  name: string;
  mount_point: string;
  fs_type: string;
  total_bytes: number;
  used_bytes: number;
  usage_percent: number;
}

export interface GuestUser {
  username: string;
  domain?: string;
  login_time?: number;
}

export interface GuestInterface {
  name: string;
  ip_addresses: string[];
  mac?: string;
}

// GuestKit push-based guest agent (FluxVM guest agent) -- distinct from the
// pull-based QEMU guest agent above (GuestInfo/getVmGuestInfo).
export interface GuestkitCriticalService {
  name: string;
  state: string;
  sub_state: string;
  reason: string;
  suggested_action: string;
}

export interface GuestkitHeartbeat {
  agent_state?: string;
  timestamp?: string;
  pending_reboot?: boolean;
  migration_ready?: boolean;
  fs_frozen?: boolean;
  critical_services_failed?: string[];
  cpu_usage_percent?: number;
  memory_usage_percent?: number;
  root_disk_usage_percent?: number;
}

export interface GuestkitHealthReport {
  guest_health?: {
    vm_hostname?: string;
    guest_health?: "unknown" | "healthy" | "degraded" | "unhealthy";
    systemd_state?: string;
    score?: number;
    critical_services?: GuestkitCriticalService[];
  };
}

export interface GuestkitAgentState {
  agent_id: string;
  hostname: string;
  agent_version: string;
  registered_at: string;
  last_seen_at?: string;
  heartbeat?: GuestkitHeartbeat;
  report?: GuestkitHealthReport;
}

export interface GuestkitActionRequest {
  id: string;
  agent_id: string;
  action: string;
  params: Record<string, unknown>;
  status: "pending" | "approved" | "rejected" | "completed" | "failed";
  requested_by: string;
  decided_by?: string;
}

export interface GuestkitActionAuditEntry {
  id: string;
  agent_id: string;
  namespace: string;
  vm_name: string;
  action: string;
  status: string;
  requested_by: string;
  requested_at: string;
  decided_by?: string;
  decided_at?: string;
}

// Network debug types
export interface NetworkDiagnostics {
  vm_name: string;
  namespace: string;
  interfaces: NetworkInterfaceDetail[];
  dns_status?: DnsStatus;
  network_events: Array<{
    reason?: string;
    message?: string;
    event_type?: string;
    last_timestamp?: string;
  }>;
  issues: NetworkIssue[];
}

export interface NetworkInterfaceDetail {
  name: string;
  ip_address?: string;
  mac_address?: string;
  network_type: string;
  network_name: string;
  status: string;
}

export interface DnsStatus {
  cluster_dns: string;
  dns_policy: string;
  search_domains: string[];
}

export interface NetworkIssue {
  severity: string;
  title: string;
  description: string;
  interface?: string;
}

// Storage intelligence types
export interface StorageIntelligence {
  vm_name: string;
  namespace: string;
  volumes: VolumeIntelligenceItem[];
  snapshots: SnapshotInfo[];
  snapshot_lineage: SnapshotLineageItem[];
  storage_health: StorageHealth;
  issues: StorageIssueItem[];
  recommendations: string[];
}

export interface VolumeIntelligenceItem {
  name: string;
  volume_type: string;
  size?: string;
  storage_class?: string;
  access_mode?: string;
  phase?: string;
  bus: string;
}

export interface SnapshotInfo {
  name: string;
  created_at?: string;
  ready: boolean;
  source_vm: string;
  size_estimate?: string;
}

export interface SnapshotLineageItem {
  name: string;
  parent?: string;
  created_at?: string;
  ready: boolean;
}

export interface StorageHealth {
  overall: string;
  pvc_bound_count: number;
  pvc_pending_count: number;
  pvc_lost_count: number;
  total_storage_requested: string;
}

export interface StorageIssueItem {
  severity: string;
  title: string;
  description: string;
  volume?: string;
}

// Plugin types
export type PluginType =
  | "backup_provider"
  | "cloud_sync"
  | "migration_tool"
  | "monitoring_exporter"
  | "network_provider"
  | "storage_provider"
  | "custom";

export type PluginStatus = "enabled" | "disabled" | "error";

export interface Plugin {
  id: string;
  name: string;
  description: string;
  version: string;
  plugin_type: PluginType;
  status: PluginStatus;
  config: Record<string, unknown>;
  capabilities: string[];
  author?: string;
  homepage?: string;
  registered_at: string;
}

export interface PluginListResponse {
  plugins: Plugin[];
  total: number;
  available_types: string[];
}

export interface PluginRegistration {
  name: string;
  description: string;
  version: string;
  plugin_type: PluginType;
  config?: Record<string, unknown>;
  capabilities?: string[];
  author?: string;
  homepage?: string;
}

// K8s Event types
export interface K8sEvent {
  name: string;
  kind?: string;
  reason?: string;
  message?: string;
  event_type?: string;
  source_component?: string;
  involved_object_name: string;
  involved_object_kind: string;
  count?: number;
  first_timestamp?: string;
  last_timestamp?: string;
}

// Platform / roadmap APIs
export interface AuthConfig {
  oidc_enabled: boolean;
  oidc_authorize_url: string | null;
  ldap_enabled?: boolean;
  openai_configured?: boolean;
  prometheus_url: string;
  grafana_url: string | null;
  local_enabled?: boolean;
  local_fallback?: boolean;
}

export interface OidcDiscoveryResult {
  configured: boolean;
  ok?: boolean;
  message?: string;
  source?: string;
  issuer?: string;
  authorization_endpoint?: string | null;
  token_endpoint?: string | null;
  userinfo_endpoint?: string | null;
  client_id?: string | null;
  redirect_uri?: string | null;
  client_secret_set?: boolean;
  admin_groups?: string[];
  developer_groups?: string[];
}

export interface VmSnapshotInfo {
  name: string;
  namespace: string;
  vm_name: string;
  phase?: string;
  ready_to_use?: boolean;
  created_at?: string;
}

export interface ClusterHealth {
  cluster_id: string;
  reachable: boolean;
  node_count: number;
  kubevirt_detected: boolean;
  message?: string;
}

export interface NotificationChannel {
  id: string;
  name: string;
  channel_type: string;
  config: Record<string, unknown>;
  events: string[];
  enabled: boolean;
  created_at: string;
}

export interface VmTemplate {
  id: string;
  name: string;
  description: string;
  cpu: number;
  memory: string;
  disk: string;
  image: string;
  source_type: string;
  network?: string;
  auto_start: boolean;
  ssh_keys: string[];
  labels: Record<string, unknown>;
  created_by: string;
  created_at: string;
  updated_at: string;
}

export interface ClusterInfo {
  id: string;
  name: string;
  description?: string;
  api_server_url: string;
  is_default: boolean;
  created_at: string;
}

export interface NetworkPolicySummary {
  name: string;
  namespace: string;
  pod_selector: Record<string, unknown>;
  policy_types: string[];
}

// ── Security groups & VM exposure ───────────────────────────────────────────

export type SecurityGroupDirection = "ingress" | "egress";
export type SecurityGroupProtocol = "tcp" | "udp" | "icmp" | "all";

export interface SecurityGroupRule {
  id: string;
  direction: SecurityGroupDirection;
  protocol: SecurityGroupProtocol;
  port_min?: number;
  port_max?: number;
  cidr: string;
  description: string;
}

export interface SecurityGroup {
  id: string;
  name: string;
  namespace: string;
  description: string;
  created_by: string;
  created_at: string;
  updated_at: string;
  rules: SecurityGroupRule[];
}

export interface CreateRuleRequest {
  direction: SecurityGroupDirection;
  protocol: SecurityGroupProtocol;
  port_min?: number;
  port_max?: number;
  cidr?: string;
  description?: string;
}

export interface CreateSecurityGroupRequest {
  name: string;
  namespace: string;
  description?: string;
  rules: CreateRuleRequest[];
}

export interface SecurityGroupCapabilities {
  network_policy_enforced: boolean;
  cilium_enforced: boolean;
}

export type ExposureMode = "nodeport" | "loadbalancer";

export interface ExposedPort {
  name: string;
  port: number;
  target_port?: number;
  protocol: string;
  node_port?: number;
}

export interface VmExposureSpec {
  mode: ExposureMode;
  ports: ExposedPort[];
  metallb_pool?: string;
}

export interface NamedNodePort {
  name: string;
  node_port: number;
}

export interface VmExposureStatus {
  mode: ExposureMode;
  ports: ExposedPort[];
  service_name: string;
  node_ports?: NamedNodePort[];
  node_addresses?: string[];
  load_balancer_ip?: string;
  ready: boolean;
}

export interface MeshNamespaceHit {
  namespace: string;
  reason: string;
}

export interface ServiceMeshStatus {
  istio: MeshNamespaceHit[];
  linkerd: MeshNamespaceHit[];
  scanned_namespaces: number;
}

export interface NetworkObservabilitySummary {
  prometheus_url: string;
  prometheus_connected: boolean;
  suggested_queries: string[];
  notes: string;
}

/** Labeled instant vector sample from Prometheus (network observability aggregates). */
export interface PromInstantSample {
  metric: Record<string, string>;
  value: number;
}

export interface LabeledSeries {
  query: string;
  samples: PromInstantSample[];
}

/** `GET /network-observability/aggregates` — pod traffic plus optional Cilium/Hubble series. */
export interface NetworkObservabilityAggregates {
  namespace_filter: string | null;
  pod_traffic_receive: LabeledSeries;
  pod_traffic_transmit: LabeledSeries;
  cilium_forward: LabeledSeries;
  hubble_flows: LabeledSeries;
  notes: string;
}

export interface ObservabilityOverview {
  service_mesh: ServiceMeshStatus;
  network: NetworkObservabilitySummary;
}

export interface BackupPolicy {
  id: string;
  name: string;
  description?: string;
  vm_selector: string;
  namespace: string;
  s3_endpoint: string;
  s3_bucket: string;
  s3_region?: string;
  schedule_cron: string;
  retention_days: number;
  enabled: boolean;
  created_by?: string;
  created_at: string;
  updated_at: string;
}

export interface GitopsRepository {
  id: string;
  name: string;
  repo_url: string;
  branch: string;
  path: string;
  cluster_id?: string;
  tool: string;
  last_sync_status?: string;
  created_at: string;
  updated_at: string;
}

// Intelligence engine types
export type RollbackSafety = "safe" | "low_risk" | "medium_risk" | "high_risk" | "irreversible";
export type IntelligenceLabel = "learned" | "correlated" | "heuristic" | "llm_assisted";

export interface EvidenceRef {
  kind: string;
  label: string;
  detail: Record<string, unknown>;
}

export interface SuggestedAction {
  action_type: string;
  description: string;
  params: Record<string, unknown>;
}

export interface ExplainableRecommendation {
  title: string;
  why: string;
  confidence: number;
  evidence: EvidenceRef[];
  impact: string;
  rollback_safety: RollbackSafety;
  actions: SuggestedAction[];
  label?: IntelligenceLabel;
}

export interface Hypothesis {
  rank: number;
  cause: string;
  confidence: number;
  evidence: EvidenceRef[];
}

export interface InvestigationStep {
  step: string;
  status: string;
  summary: string;
  duration_ms?: number;
}

export interface CopilotResponse {
  question: string;
  scope: {
    kind: string;
    vm_id?: string;
    incident_id?: string;
    namespace?: string;
    vm_name?: string;
  };
  hypotheses: Hypothesis[];
  recommendations: ExplainableRecommendation[];
  trace: InvestigationStep[];
  narrative?: string;
  session_id?: string;
}

export interface ClusterIntelligenceForecast {
  cpu_exhaustion_hours?: number;
  memory_exhaustion_hours?: number;
  storage_exhaustion_hours?: number;
  confidence: number;
  drivers: string[];
  recommendations: ExplainableRecommendation[];
  timestamp: string;
}

export type MigrationRiskLevel = "low" | "medium" | "high" | "critical";

export interface MigrationRiskAssessment {
  vm_id: string;
  risk_level: MigrationRiskLevel;
  predicted_downtime_sec: number;
  bandwidth_required_bps: number;
  rollback_confidence: number;
  recommendations: ExplainableRecommendation[];
  evidence: EvidenceRef[];
}

export interface IncidentGraphNode {
  id: string;
  kind: string;
  label: string;
  metadata?: Record<string, unknown>;
}

export interface IncidentGraphEdge {
  from: string;
  to: string;
  relation: string;
}

export interface IncidentGraph {
  incident_id: string;
  nodes: IncidentGraphNode[];
  edges: IncidentGraphEdge[];
}

export interface PlacementScore {
  node_name: string;
  score: number;
  reasons: string[];
}

export interface PlacementResult {
  vm_id: string;
  candidates: PlacementScore[];
  recommendations: ExplainableRecommendation[];
}

export interface FederationSummary {
  clusters: Array<{
    cluster_id: string;
    cluster_name: string;
    active_incidents: number;
    total_vms: number;
    cpu_usage_percent: number;
    memory_usage_percent: number;
  }>;
  recommendations: ExplainableRecommendation[];
}

export interface CapacityOffer {
  poolName: string;
  displayName: string;
  tee: string;
  runtimeClass: string;
  availableNodes: number;
  readyNodes: number;
  gpu: boolean;
  region?: string;
  tier: string;
  phase: string;
  score: number;
}

export interface CapacityMarketplace {
  offers: CapacityOffer[];
  recommendations: ExplainableRecommendation[];
  timestamp: string;
}

export interface SelfTuningSignal {
  id: string;
  severity: string;
  summary: string;
  source: string;
}

export interface SelfTuningStatus {
  mode: string;
  activeSignals: SelfTuningSignal[];
  recommendations: ExplainableRecommendation[];
  timestamp: string;
}

export interface DashboardCatalogEntry {
  id: string;
  title: string;
  description: string;
  category: string;
  prometheusQueries: string[];
  grafanaPath?: string;
}

export interface MonitoringDashboardList {
  grafanaUrl: string | null;
  dashboards: DashboardCatalogEntry[];
}

/** GET /confidential/hub/bundle -- everything the Confidential Hub page and its cards
 * need in one response, replacing ~24 independent round trips with one. */
export interface ConfidentialHubBundle {
  capabilities: TeeCapabilities;
  fleetTrustScores: NetworkTrustScore[];
  sovereign: SovereignConfig;
  images: MeasuredImageManifest[];
  runtimePools: RuntimePoolEntry[];
  fabricReadiness: FabricReadiness;
  platformSummary: PlatformSummary;
  firmwareInventory: FirmwareInventory | null;
  gpuQuotaUsage: GpuQuotaUsage | null;
  kataTemplates: KataWorkloadTemplate[];
  kataCatalog: KataCatalog;
  kataInventory: KataInventory;
  kataPreflight: KataPreflight;
  fabricFeatureStatus: Record<string, FeatureStatus>;
  monitoringDashboards: MonitoringDashboardList;
  trustDomains: TrustDomain[];
  confidentialAudit: ConfidentialAuditEvent[];
  spireStatus: SpireStatus;
  quarantine: QuarantineRecord[];
  compositeStatus: CompositeStatus;
}

export interface TwinSimulationResult {
  vm_id: string;
  cpu_throttle_risk: number;
  memory_pressure_risk: number;
  migration_copy_time_sec?: number;
  recommendations: ExplainableRecommendation[];
  feature_status: string;
}

