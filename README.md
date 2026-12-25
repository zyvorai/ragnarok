<p align="center">
  <img src="docs/images/banner.svg" alt="Ragnarok: a console for Kata Containers pods on Kubernetes" width="100%">
</p>

# Ragnarok

[Website](https://zyvorai.github.io/ragnarok/) · [Licence](LICENSE) · [Changelog](CHANGELOG.md)

A web console and API for running [Kata Containers](https://katacontainers.io/) pods on Kubernetes.

Ragnarok does not install Kata Containers and does not run virtual machines itself.
It works with the RuntimeClasses your cluster already has.

## What it does

- Lists the Kata RuntimeClasses and how many ready nodes match each one.
- Keeps runtime pools: a RuntimeClass plus a node selector. Four are built in
  (`kata`, `kata-snp`, `kata-tdx`, `kata-gpu-snp`); administrators can add more.
- Creates, lists and deletes pods that use a pool. It only lists and deletes pods it created.
- Offers a few pod templates.
- Compares a launch digest you paste with an allow list.
- Signs users in (local, OIDC, LDAP), with MFA, roles, namespace limits and an audit log.

## Limits

- It reads the Kubernetes API only. It cannot tell whether a node has KVM or
  SEV-SNP/TDX hardware, or whether a pod will start.
- The digest comparison is a string match, not remote attestation.
- A pool named for SEV-SNP or TDX only selects a RuntimeClass. It proves nothing
  about the hardware underneath.
- No container images are published for this version; build them yourself.

## How it fits together

![Browser, web server, Ragnarok API, database and Kubernetes API; the kubelet, not Ragnarok, starts the pods](docs/images/architecture.svg)

## Quickstart from source

Needs Rust 1.100 or newer, Node.js 26, `openssl` and `htpasswd`.

```bash
git clone https://github.com/zyvorai/ragnarok && cd ragnarok

# terminal 1: the API on http://localhost:5010
export JWT_SECRET=$(openssl rand -base64 32)
export RAGNAROK_ADMIN_PASSWORD_HASH=$(htpasswd -nbBC 12 '' 'choose-a-password' | cut -d: -f2)
export DATABASE_URL="sqlite://$PWD/ragnarok.db?mode=rwc"
cd backend && cargo run

# terminal 2: the console on http://localhost:3000
cd frontend && npm ci && npm run dev
```

Sign in as `admin`. The API uses your current kubeconfig (`KUBECONFIG`); without a
cluster you can still sign in, and the cluster pages say that none is configured.

## Install with Helm

Build the two images from `backend/` and `frontend/`, push them to your registry, then:

```bash
helm install ragnarok ./charts/ragnarok \
  --set backend.image.repository=REGISTRY/ragnarok-backend \
  --set frontend.image.repository=REGISTRY/ragnarok-frontend \
  --set security.adminPasswordHash="$RAGNAROK_ADMIN_PASSWORD_HASH" \
  --set license.key="$RAGNAROK_LICENSE_KEY"
```

The chart runs in `production` mode, which needs a signed licence token
([docs/LICENSING.md](docs/LICENSING.md)). `charts/zyvor-confidential-kata` only
adds RuntimeClass objects; Kata itself must be installed on the nodes.

## Licence

**Free** on up to 3 nodes for your own use, production included.\
**Free to evaluate** for 60 days on any number of nodes (not for production).\
**Anything else** needs a paid order: [pricing](https://zyvor.dev/pricing) · sales@zyvor.dev

Source-available under the [Zyvor Production Licence v2.0](LICENSE) with the
[Free Use Addendum](FREE-USE-ADDENDUM.md). Those files are the terms; this is a summary.
Earlier releases keep the licence they shipped with.
