#!/usr/bin/env bash
# Applied on the remote host by deploy-all-remote.sh when --with-oidc is set.
# Expects cwd = ragnarok checkout; SUDO may be set.
set -euo pipefail

SUDO="${SUDO:-}"
ENV_FILE="${1:-k8s/base/oidc-env.generated.env}"
PROXY_TMPL="${2:-k8s/base/oidc-idp-proxy.yaml}"

if [ ! -f "$ENV_FILE" ]; then
  echo "[oidc] missing $ENV_FILE" >&2
  exit 1
fi

echo '[oidc] Deploying hostNetwork OIDC IdP proxy + backend OIDC env'
UPSTREAM="$(grep '^RAGNAROK_OIDC_PROXY_UPSTREAM=' "$ENV_FILE" | cut -d= -f2- || true)"
if [ -z "$UPSTREAM" ]; then
  UPSTREAM="$(grep '^OIDC_ISSUER=' "$ENV_FILE" | cut -d= -f2- | sed -E 's#(https?://[^/]+).*#\1#')"
fi
UPSTREAM_HOST="$(echo "$UPSTREAM" | sed -E 's#https?://##')"

if [ -f "$PROXY_TMPL" ]; then
  sed -e "s|__OIDC_PROXY_UPSTREAM__|${UPSTREAM}|g" \
      -e "s|__OIDC_PROXY_HOST__|${UPSTREAM_HOST}|g" \
      "$PROXY_TMPL" > /tmp/ragnarok-oidc-idp-proxy.yaml
  ${SUDO} kubectl apply -f /tmp/ragnarok-oidc-idp-proxy.yaml
  ${SUDO} kubectl -n ragnarok-oidc rollout status deployment/ragnarok-oidc-idp-proxy --timeout=120s || true
  ${SUDO} kubectl -n ragnarok delete deploy,svc,cm -l app=ragnarok-oidc-idp-proxy --ignore-not-found 2>/dev/null || true
else
  echo "[oidc] WARN: $PROXY_TMPL missing"
fi

ENV_ARGS="$(python3 - <<PY
from pathlib import Path
pairs = []
for line in Path("${ENV_FILE}").read_text().splitlines():
    line = line.strip()
    if not line or line.startswith("#") or "=" not in line:
        continue
    k, v = line.split("=", 1)
    if k == "RAGNAROK_OIDC_PROXY_UPSTREAM":
        continue
    pairs.append(f"{k}={v}")
print(" ".join(pairs))
PY
)"
# shellcheck disable=SC2086
${SUDO} kubectl set env deployment/ragnarok-backend -n ragnarok $ENV_ARGS
echo '[oidc] OIDC env applied (authorize=public IdP; token/userinfo=in-cluster proxy)'
