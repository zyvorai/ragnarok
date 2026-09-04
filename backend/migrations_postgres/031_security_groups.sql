-- Security groups: named, reusable rule sets (OpenStack-style) that can be attached to
-- multiple VMs and edited independently of any single VM. DB rows are the source of
-- truth; a generated NetworkPolicy/CiliumNetworkPolicy per VM is a derived artifact,
-- regenerated on every attach/detach/edit (see services/security_group_service.rs).
CREATE TABLE IF NOT EXISTS security_groups (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    namespace TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    created_by TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP::text),
    updated_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP::text),
    UNIQUE(namespace, name)
);

CREATE TABLE IF NOT EXISTS security_group_rules (
    id TEXT PRIMARY KEY,
    security_group_id TEXT NOT NULL REFERENCES security_groups(id) ON DELETE CASCADE,
    direction TEXT NOT NULL CHECK (direction IN ('ingress', 'egress')),
    protocol TEXT NOT NULL CHECK (protocol IN ('tcp', 'udp', 'icmp', 'all')),
    port_min INTEGER,
    port_max INTEGER,
    cidr TEXT NOT NULL DEFAULT '0.0.0.0/0',
    description TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP::text)
);
CREATE INDEX IF NOT EXISTS idx_sg_rules_group ON security_group_rules(security_group_id);

CREATE TABLE IF NOT EXISTS vm_security_groups (
    vm_namespace TEXT NOT NULL,
    vm_name TEXT NOT NULL,
    security_group_id TEXT NOT NULL REFERENCES security_groups(id) ON DELETE CASCADE,
    attached_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP::text),
    PRIMARY KEY (vm_namespace, vm_name, security_group_id)
);
CREATE INDEX IF NOT EXISTS idx_vm_sg_group ON vm_security_groups(security_group_id);

-- One row per VM (single Service, single mode, list of ports) -- the simplest v1 shape;
-- a future need for mixed NodePort+LoadBalancer per VM would be a schema migration.
CREATE TABLE IF NOT EXISTS vm_exposures (
    vm_namespace TEXT NOT NULL,
    vm_name TEXT NOT NULL,
    mode TEXT NOT NULL CHECK (mode IN ('nodeport', 'loadbalancer')),
    ports TEXT NOT NULL DEFAULT '[]',
    metallb_pool TEXT,
    service_name TEXT NOT NULL,
    created_by TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP::text),
    updated_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP::text),
    PRIMARY KEY (vm_namespace, vm_name)
);
