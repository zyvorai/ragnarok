#!/usr/bin/env bash
# ============================================================================
# provision-keycloak-ragnarok-oidc.sh — Create/update Keycloak realm for Ragnarok SSO
# ============================================================================
# Uses the shared ZyvorAI Keycloak on 175.110.122.71:30180 (same IdP as zeus-os).
# SSH to the IdP host (key-based): sus@175.110.122.71 — not required for Admin API
# when NodePort 30180 is reachable from this machine.
#
# Creates:
#   realm: ragnarok (sslRequired=NONE for HTTP IdP)
#   client: ragnarok (confidential, standard flow)
#   groups: ragnarok-admins, ragnarok-developers + Group Membership mapper → "groups"
#   user: admin / admin@321 in ragnarok-admins
#
# Usage:
#   ./scripts/provision-keycloak-ragnarok-oidc.sh
#   KEYCLOAK_URL=http://175.110.122.71:30180 \
#   KEYCLOAK_ADMIN_PASS=Admin@321 \
#   RAGNAROK_OIDC_REDIRECT_URI=http://212.8.248.187:30061/auth/callback \
#     ./scripts/provision-keycloak-ragnarok-oidc.sh
#
# Env:
#   KEYCLOAK_URL              default http://175.110.122.71:30180
#   KEYCLOAK_ADMIN_USER       default admin
#   KEYCLOAK_ADMIN_PASS       default Admin@321 (master realm)
#   KEYCLOAK_REALM            default ragnarok
#   KEYCLOAK_CLIENT_ID        default ragnarok
#   RAGNAROK_OIDC_REDIRECT_URI  default http://212.8.248.187:30061/auth/callback
#   REALM_ADMIN_USER          default admin
#   REALM_ADMIN_PASS          default admin@321
# ============================================================================
set -euo pipefail

KEYCLOAK_URL="${KEYCLOAK_URL:-http://175.110.122.71:30180}"
KEYCLOAK_ADMIN_USER="${KEYCLOAK_ADMIN_USER:-admin}"
KEYCLOAK_ADMIN_PASS="${KEYCLOAK_ADMIN_PASS:-Admin@321}"
REALM="${KEYCLOAK_REALM:-ragnarok}"
CLIENT_ID="${KEYCLOAK_CLIENT_ID:-ragnarok}"
REDIRECT_URI="${RAGNAROK_OIDC_REDIRECT_URI:-${OIDC_REDIRECT_URI:-http://212.8.248.187:30061/auth/callback}}"
REALM_ADMIN_USER="${REALM_ADMIN_USER:-admin}"
REALM_ADMIN_PASS="${REALM_ADMIN_PASS:-admin@321}"
ADMIN_GROUP="ragnarok-admins"
DEV_GROUP="ragnarok-developers"

need() { command -v "$1" >/dev/null 2>&1 || { echo "error: $1 required" >&2; exit 1; }; }
need curl
need python3

echo "==> Keycloak Admin token (${KEYCLOAK_URL})"
TOKEN="$(curl -sS -m 30 -X POST "${KEYCLOAK_URL}/realms/master/protocol/openid-connect/token" \
  -d "client_id=admin-cli" \
  -d "username=${KEYCLOAK_ADMIN_USER}" \
  -d "password=${KEYCLOAK_ADMIN_PASS}" \
  -d "grant_type=password" | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d.get("access_token","") or sys.exit("auth failed: "+str(d)))')"

AUTH=( -H "Authorization: Bearer ${TOKEN}" -H "Content-Type: application/json" )

kc() {
  local method="$1" path="$2"
  shift 2
  curl -sS -m 60 -X "$method" "${AUTH[@]}" "${KEYCLOAK_URL}${path}" "$@"
}

echo "==> Ensure realm '${REALM}' (sslRequired=NONE)"
EXISTING="$(kc GET "/admin/realms/${REALM}" -o /dev/null -w '%{http_code}' || true)"
if [ "$EXISTING" = "404" ]; then
  kc POST "/admin/realms" -d "$(python3 - <<PY
import json
print(json.dumps({
  "realm": "${REALM}",
  "enabled": True,
  "sslRequired": "none",
  "registrationAllowed": False,
  "loginWithEmailAllowed": True,
  "duplicateEmailsAllowed": False,
}))
PY
)" >/dev/null
  echo "    created realm ${REALM}"
else
  kc PUT "/admin/realms/${REALM}" -d "$(python3 - <<PY
import json
print(json.dumps({
  "realm": "${REALM}",
  "enabled": True,
  "sslRequired": "none",
}))
PY
)" >/dev/null
  echo "    realm ${REALM} already exists — sslRequired set to none"
fi

ensure_group() {
  local name="$1"
  local found
  found="$(kc GET "/admin/realms/${REALM}/groups" | python3 -c "
import sys,json
name='${name}'
for g in json.load(sys.stdin):
  if g.get('name')==name:
    print(g['id']); break
")"
  if [ -n "$found" ]; then
    echo "    group ${name} ok (${found})"
    echo "$found"
    return
  fi
  kc POST "/admin/realms/${REALM}/groups" -d "{\"name\":\"${name}\"}" >/dev/null
  found="$(kc GET "/admin/realms/${REALM}/groups" | python3 -c "
import sys,json
name='${name}'
for g in json.load(sys.stdin):
  if g.get('name')==name:
    print(g['id']); break
")"
  echo "    created group ${name} (${found})"
  echo "$found"
}

echo "==> Groups"
ADMIN_GROUP_ID="$(ensure_group "${ADMIN_GROUP}" | tail -1)"
DEV_GROUP_ID="$(ensure_group "${DEV_GROUP}" | tail -1)"

echo "==> Client '${CLIENT_ID}'"
CLIENT_UUID="$(kc GET "/admin/realms/${REALM}/clients?clientId=${CLIENT_ID}" | python3 -c '
import sys,json
cs=json.load(sys.stdin)
print(cs[0]["id"] if cs else "")
')"

CLIENT_BODY="$(python3 - <<PY
import json
print(json.dumps({
  "clientId": "${CLIENT_ID}",
  "name": "Ragnarok",
  "enabled": True,
  "publicClient": False,
  "secret": None,
  "protocol": "openid-connect",
  "standardFlowEnabled": True,
  "directAccessGrantsEnabled": True,
  "serviceAccountsEnabled": False,
  "redirectUris": ["${REDIRECT_URI}"],
  "webOrigins": ["+"],
}))
PY
)"

if [ -z "$CLIENT_UUID" ]; then
  kc POST "/admin/realms/${REALM}/clients" -d "$CLIENT_BODY" >/dev/null
  CLIENT_UUID="$(kc GET "/admin/realms/${REALM}/clients?clientId=${CLIENT_ID}" | python3 -c '
import sys,json
print(json.load(sys.stdin)[0]["id"])
')"
  echo "    created client ${CLIENT_ID} (${CLIENT_UUID})"
else
  # Preserve existing secret; only update redirect / flags
  kc PUT "/admin/realms/${REALM}/clients/${CLIENT_UUID}" -d "$(python3 - <<PY
import json
print(json.dumps({
  "id": "${CLIENT_UUID}",
  "clientId": "${CLIENT_ID}",
  "name": "Ragnarok",
  "enabled": True,
  "publicClient": False,
  "protocol": "openid-connect",
  "standardFlowEnabled": True,
  "directAccessGrantsEnabled": True,
  "redirectUris": ["${REDIRECT_URI}"],
  "webOrigins": ["+"],
}))
PY
)" >/dev/null
  echo "    updated client ${CLIENT_ID} (${CLIENT_UUID})"
fi

CLIENT_SECRET="$(kc GET "/admin/realms/${REALM}/clients/${CLIENT_UUID}/client-secret" | python3 -c 'import sys,json; print(json.load(sys.stdin).get("value",""))')"
if [ -z "$CLIENT_SECRET" ]; then
  CLIENT_SECRET="$(kc POST "/admin/realms/${REALM}/clients/${CLIENT_UUID}/client-secret" | python3 -c 'import sys,json; print(json.load(sys.stdin).get("value",""))')"
fi

echo "==> Group Membership mapper → claim 'groups'"
MAPPERS="$(kc GET "/admin/realms/${REALM}/clients/${CLIENT_UUID}/protocol-mappers/models")"
HAS_GROUPS="$(echo "$MAPPERS" | python3 -c '
import sys,json
print("yes" if any(m.get("name")=="groups" for m in json.load(sys.stdin)) else "no")
')"
if [ "$HAS_GROUPS" != "yes" ]; then
  kc POST "/admin/realms/${REALM}/clients/${CLIENT_UUID}/protocol-mappers/models" -d "$(python3 - <<'PY'
import json
print(json.dumps({
  "name": "groups",
  "protocol": "openid-connect",
  "protocolMapper": "oidc-group-membership-mapper",
  "consentRequired": False,
  "config": {
    "full.path": "false",
    "id.token.claim": "true",
    "access.token.claim": "true",
    "userinfo.token.claim": "true",
    "claim.name": "groups",
  },
}))
PY
)" >/dev/null
  echo "    mapper created"
else
  echo "    mapper already present"
fi

echo "==> Realm user ${REALM_ADMIN_USER}"
USER_ID="$(kc GET "/admin/realms/${REALM}/users?username=${REALM_ADMIN_USER}&exact=true" | python3 -c '
import sys,json
us=json.load(sys.stdin)
print(us[0]["id"] if us else "")
')"
if [ -z "$USER_ID" ]; then
  kc POST "/admin/realms/${REALM}/users" -d "$(python3 - <<PY
import json
print(json.dumps({
  "username": "${REALM_ADMIN_USER}",
  "enabled": True,
  "emailVerified": True,
  "email": "admin@ragnarok.local",
  "firstName": "Ragnarok",
  "lastName": "Admin",
}))
PY
)" >/dev/null
  USER_ID="$(kc GET "/admin/realms/${REALM}/users?username=${REALM_ADMIN_USER}&exact=true" | python3 -c '
import sys,json
print(json.load(sys.stdin)[0]["id"])
')"
  echo "    created user ${REALM_ADMIN_USER}"
else
  echo "    user ${REALM_ADMIN_USER} exists (${USER_ID})"
fi

kc PUT "/admin/realms/${REALM}/users/${USER_ID}/reset-password" -d "$(python3 - <<PY
import json
print(json.dumps({"type":"password","value":"${REALM_ADMIN_PASS}","temporary":False}))
PY
)" >/dev/null

# Join admin group if missing
USER_GROUPS="$(kc GET "/admin/realms/${REALM}/users/${USER_ID}/groups")"
IN_ADMIN="$(echo "$USER_GROUPS" | python3 -c "
import sys,json
gid='${ADMIN_GROUP_ID}'
print('yes' if any(g.get('id')==gid for g in json.load(sys.stdin)) else 'no')
")"
if [ "$IN_ADMIN" != "yes" ]; then
  kc PUT "/admin/realms/${REALM}/users/${USER_ID}/groups/${ADMIN_GROUP_ID}" >/dev/null
  echo "    added ${REALM_ADMIN_USER} to ${ADMIN_GROUP}"
fi

WELLKNOWN="$(curl -sS -m 15 "${KEYCLOAK_URL}/realms/${REALM}/.well-known/openid-configuration" | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d.get("issuer","")+" | auth="+d.get("authorization_endpoint",""))')"

cat <<EOF

==============================================================================
Ragnarok Keycloak OIDC ready
==============================================================================
Issuer:       ${KEYCLOAK_URL}/realms/${REALM}
Client ID:    ${CLIENT_ID}
Client secret:${CLIENT_SECRET}
Redirect URI: ${REDIRECT_URI}
SSO user:     ${REALM_ADMIN_USER} / ${REALM_ADMIN_PASS}  (group ${ADMIN_GROUP})
Discovery:    ${WELLKNOWN}

Deploy:
  set -a && source contrib/zyvorai-oidc-keycloak.env.example && set +a
  RAGNAROK_ADMIN_PASSWORD='admin@321' \\
  OIDC_CLIENT_SECRET='${CLIENT_SECRET}' \\
    ./scripts/deploy-remote.sh 212.8.248.187 sus --with-oidc
==============================================================================
EOF
