# Shared SSH options for deploy / verify scripts (password or key auth).
# shellcheck shell=bash

remote_ssh_init() {
  SSH_OPTS=(
    -o StrictHostKeyChecking=no
    -o ServerAliveInterval=30
    -o ServerAliveCountMax=120
    -o TCPKeepAlive=yes
  )
  local key="${DEPLOY_SSH_KEY:-}"
  if [ -n "$key" ] && [ -f "$key" ]; then
    SSH_OPTS+=(-i "$key")
  elif [ -f "${HOME}/.ssh/deploy_key" ]; then
    SSH_OPTS+=(-i "${HOME}/.ssh/deploy_key")
  fi
}

remote_ssh() {
  local pass="${DEPLOY_PASS:-${PASS:-}}"
  if [ -n "$pass" ] && command -v sshpass &>/dev/null; then
    SSHPASS="$pass" sshpass -e ssh "${SSH_OPTS[@]}" "$@"
  else
    ssh "${SSH_OPTS[@]}" "$@"
  fi
}

remote_ssh_fail() {
  local remote="$1"
  local detail="$2"
  if [ "${DEPLOY_UI_ACTIVE:-}" = "1" ] && [ -n "${DEPLOY_UI_RED:-}" ]; then
    echo -e "  ${DEPLOY_UI_RED}${DEPLOY_UI_BOLD}❌${DEPLOY_UI_RESET}  ${DEPLOY_UI_RED}Cannot SSH to ${remote}${DEPLOY_UI_RESET}" >&2
    while IFS= read -r line || [ -n "$line" ]; do
      [ -n "$line" ] && echo -e "     ${DEPLOY_UI_DIM}${line}${DEPLOY_UI_RESET}" >&2
    done <<< "$detail"
  else
    echo "  ❌  Cannot SSH to ${remote}" >&2
    while IFS= read -r line || [ -n "$line" ]; do
      [ -n "$line" ] && echo "     ${line}" >&2
    done <<< "$detail"
  fi
}

# Verify SSH connectivity; print remote $HOME on success, fail with ssh stderr on error.
remote_ssh_verify() {
  local remote="$1"
  local out rc=0
  out=$(remote_ssh "$remote" "echo \$HOME" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ]; then
    remote_ssh_fail "$remote" "$out"
    return 1
  fi
  printf '%s\n' "$out"
}

remote_scp() {
  scp "${SSH_OPTS[@]}" "$@"
}
