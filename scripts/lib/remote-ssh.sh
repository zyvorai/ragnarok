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

remote_scp() {
  scp "${SSH_OPTS[@]}" "$@"
}
