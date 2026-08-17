# shellcheck shell=bash
# Shared colors, banners, and log helpers for deploy-remote / deploy-all-remote.

deploy_ui_init() {
    if [ -t 1 ]; then
        DEPLOY_UI_TTY=1
        DEPLOY_UI_RESET=$'\033[0m'
        DEPLOY_UI_BOLD=$'\033[1m'
        DEPLOY_UI_DIM=$'\033[2m'
        DEPLOY_UI_RED=$'\033[0;31m'
        DEPLOY_UI_GREEN=$'\033[0;32m'
        DEPLOY_UI_YELLOW=$'\033[0;33m'
        DEPLOY_UI_BLUE=$'\033[0;34m'
        DEPLOY_UI_MAGENTA=$'\033[0;35m'
        DEPLOY_UI_CYAN=$'\033[0;36m'
        DEPLOY_UI_WHITE=$'\033[1;37m'
        DEPLOY_UI_BG_BLUE=$'\033[44m'
    else
        DEPLOY_UI_TTY=0
        DEPLOY_UI_RESET=""
        DEPLOY_UI_BOLD=""
        DEPLOY_UI_DIM=""
        DEPLOY_UI_RED=""
        DEPLOY_UI_GREEN=""
        DEPLOY_UI_YELLOW=""
        DEPLOY_UI_BLUE=""
        DEPLOY_UI_MAGENTA=""
        DEPLOY_UI_CYAN=""
        DEPLOY_UI_WHITE=""
        DEPLOY_UI_BG_BLUE=""
    fi
}

deploy_ui_banner() {
    local host="${1:-}"
    local user="${2:-}"
    local target=""
    if [ -n "$host" ] && [ -n "$user" ]; then
        target="${user}@${host}"
    fi

    echo ""
    echo -e "${DEPLOY_UI_CYAN}${DEPLOY_UI_BOLD}"
    cat <<'EOF'
    ⚔️  ╔═══════════════════════════════════════════════════════╗
        ║                                                       ║
        ║     🌌  R A G N A R O K   ·   R E M O T E  D E P L O Y  ║
        ║                                                       ║
        ╚═══════════════════════════════════════════════════════╝
EOF
    echo -e "${DEPLOY_UI_RESET}"

    if [ -n "$target" ]; then
        echo -e "  ${DEPLOY_UI_MAGENTA}🎯 Target${DEPLOY_UI_RESET}     ${DEPLOY_UI_WHITE}${DEPLOY_UI_BOLD}${target}${DEPLOY_UI_RESET}"
    fi
    echo -e "  ${DEPLOY_UI_DIM}🕐 $(date '+%Y-%m-%d %H:%M:%S')${DEPLOY_UI_RESET}"
    echo ""
}

deploy_ui_rule() {
    local char="${1:-═}"
    local width="${2:-40}"
    printf '  %*s\n' "$width" '' | tr ' ' "$char"
}

deploy_ui_log_step() {
    # shellcheck disable=SC2128
    echo -e "${DEPLOY_UI_DIM}[$(date +"%H:%M:%S")]${DEPLOY_UI_RESET} ${DEPLOY_UI_WHITE}$*${DEPLOY_UI_RESET}"
}

deploy_ui_start_phase() {
    # shellcheck disable=SC2128
    echo -e "${DEPLOY_UI_BLUE}${DEPLOY_UI_BOLD}▶${DEPLOY_UI_RESET} ${DEPLOY_UI_CYAN}${DEPLOY_UI_BOLD}$*${DEPLOY_UI_RESET}"
}

deploy_ui_end_phase() {
    local elapsed="$1"
    local name="$2"
    echo -e "${DEPLOY_UI_GREEN}${DEPLOY_UI_BOLD}✔${DEPLOY_UI_RESET} ${DEPLOY_UI_GREEN}${name}${DEPLOY_UI_RESET} ${DEPLOY_UI_DIM}finished in ${elapsed}${DEPLOY_UI_RESET}"
}

deploy_ui_info() {
    echo -e "  ${DEPLOY_UI_GREEN}✅${DEPLOY_UI_RESET}  $*"
}

deploy_ui_warn() {
    echo -e "  ${DEPLOY_UI_YELLOW}⚠️${DEPLOY_UI_RESET}  ${DEPLOY_UI_YELLOW}$*${DEPLOY_UI_RESET}"
}

deploy_ui_error() {
    echo -e "  ${DEPLOY_UI_RED}${DEPLOY_UI_BOLD}❌${DEPLOY_UI_RESET}  ${DEPLOY_UI_RED}$*${DEPLOY_UI_RESET}" >&2
    exit 1
}

deploy_ui_success_box() {
    local total="$1"
    local host="$2"
    local admin_pass="${3:?deploy_ui_success_box requires the generated admin password as \$3}"
    echo ""
    echo -e "${DEPLOY_UI_GREEN}${DEPLOY_UI_BOLD}"
    echo "  ╔════════════════════════════════════════════════════════╗"
    echo "  ║  🎉  DEPLOYMENT COMPLETE — ALL SYSTEMS GO!             ║"
    echo "  ╚════════════════════════════════════════════════════════╝"
    echo -e "${DEPLOY_UI_RESET}"
    echo -e "  ${DEPLOY_UI_MAGENTA}⏱️  Total${DEPLOY_UI_RESET}      ${DEPLOY_UI_WHITE}${total}${DEPLOY_UI_RESET}"
    echo -e "  ${DEPLOY_UI_CYAN}🌐 UI${DEPLOY_UI_RESET}         ${DEPLOY_UI_BOLD}http://${host}:30061${DEPLOY_UI_RESET}"
    echo -e "  ${DEPLOY_UI_CYAN}🔌 API${DEPLOY_UI_RESET}        ${DEPLOY_UI_BOLD}http://${host}:30062${DEPLOY_UI_RESET}"
    echo -e "  ${DEPLOY_UI_YELLOW}🔐 Login${DEPLOY_UI_RESET}      ${DEPLOY_UI_BOLD}admin${DEPLOY_UI_RESET} ${DEPLOY_UI_DIM}/${DEPLOY_UI_RESET} ${DEPLOY_UI_BOLD}${admin_pass}${DEPLOY_UI_RESET}  ${DEPLOY_UI_DIM}(save this — not shown again)${DEPLOY_UI_RESET}"
    echo -e "  ${DEPLOY_UI_DIM}📊 kubectl${DEPLOY_UI_RESET}   kubectl get pods -n ragnarok"
    echo -e "  ${DEPLOY_UI_DIM}💡 Ingress${DEPLOY_UI_RESET}   kubectl get ingress -n ragnarok"
    echo ""
}

deploy_ui_stream_prefix() {
    local label="$1"
    local color="${2:-$DEPLOY_UI_DIM}"
    echo -e "  ${color}[${label}]${DEPLOY_UI_RESET} "
}

deploy_ui_header_lines() {
    local remote="$1"
    local checkout="$2"
    local ctr="$3"
    local k8s_rt="$4"
    local cluster="$5"
    local started="$6"
    local quick="$7"
    local fast="$8"
    local with_deps="$9"

    echo -e "${DEPLOY_UI_MAGENTA}${DEPLOY_UI_BOLD}🔥 Ragnarok full K8s deploy${DEPLOY_UI_RESET} ${DEPLOY_UI_DIM}(VMRogue-style driver)${DEPLOY_UI_RESET}"
    echo -e "  ${DEPLOY_UI_CYAN}📡 Target${DEPLOY_UI_RESET}     ${DEPLOY_UI_WHITE}${remote}${DEPLOY_UI_RESET}"
    echo -e "  ${DEPLOY_UI_CYAN}📁 Remote${DEPLOY_UI_RESET}     ${DEPLOY_UI_DIM}${checkout}${DEPLOY_UI_RESET}"
    echo -e "  ${DEPLOY_UI_CYAN}🐳 Builder${DEPLOY_UI_RESET}   ${ctr}"
    echo -e "  ${DEPLOY_UI_CYAN}☸️  Import${DEPLOY_UI_RESET}    ${k8s_rt}"
    echo -e "  ${DEPLOY_UI_CYAN}🧭 Cluster${DEPLOY_UI_RESET}   ${cluster}"
    echo -e "  ${DEPLOY_UI_CYAN}🕒 Started${DEPLOY_UI_RESET}   ${started}"
    if [ "$quick" = true ]; then
        echo -e "  ${DEPLOY_UI_YELLOW}⏭️  Mode${DEPLOY_UI_RESET}      ${DEPLOY_UI_YELLOW}--quick${DEPLOY_UI_RESET} ${DEPLOY_UI_DIM}(manifests only)${DEPLOY_UI_RESET}"
    fi
    if [ "$fast" = true ]; then
        echo -e "  ${DEPLOY_UI_YELLOW}⚡ Mode${DEPLOY_UI_RESET}      ${DEPLOY_UI_YELLOW}--fast${DEPLOY_UI_RESET} ${DEPLOY_UI_DIM}(skip preflight)${DEPLOY_UI_RESET}"
    fi
    if [ "$with_deps" = true ]; then
        echo -e "  ${DEPLOY_UI_GREEN}📦 Bootstrap${DEPLOY_UI_RESET}  ${DEPLOY_UI_GREEN}install-deps enabled${DEPLOY_UI_RESET}"
    fi
    echo ""
}
