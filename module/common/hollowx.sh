#!/system/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# HollowX Unified CLI & WebUI Helper

MODDIR="${0%/*}/.."
[ -f "${MODDIR}/module.prop" ] || MODDIR="/data/adb/modules/hollowx"

BASE_DIR="/data/adb/hollowx"
CONFIG_FILE="${BASE_DIR}/config/config.toml"
STATE_DIR="${BASE_DIR}/state"
SAFE_MODE_FILE="${STATE_DIR}/safe_mode"
MAIN_LOG="${BASE_DIR}/logs/hollowx.log"
BG_LOG="${BASE_DIR}/ssaid_bootguard.log"

KSUWEBUI_PKG="io.github.a13e300.ksuwebui"
KSUWEBUI_ACTIVITY="io.github.a13e300.ksuwebui/.WebUIActivity"
KSUWEBUI_URL="https://github.com/5ec1cff/KsuWebUIStandalone/releases/latest"
WEBUIX_PKG="com.dergoogler.mmrl.wx"
WEBUIX_ACTIVITY="com.dergoogler.mmrl.wx/.ui.webui.WebUIActivity"
MMRL_PKG="com.dergoogler.mmrl"
MMRL_ACTIVITY="com.dergoogler.mmrl/.ui.activity.webui.WebUIActivity"
MMRL_URL="https://github.com/MMRLApp/MMRL/releases/latest"

is_pkg_installed() {
    pm path "$1" >/dev/null 2>&1
}

try_start_webui() {
    _am_out=$(am start -n "$1" -e "$2" hollowx 2>&1)
    _am_rc=$?
    if [ "$_am_rc" -eq 0 ]; then
        case "$_am_out" in
            *Error:*|*Exception*) return 1 ;;
            *) return 0 ;;
        esac
    fi
    return 1
}

cmd_open_webui() {
    if is_pkg_installed "$KSUWEBUI_PKG" && try_start_webui "$KSUWEBUI_ACTIVITY" id; then
        echo "[HollowX] Opened WebUI via KsuWebUIStandalone"
        return 0
    fi
    if is_pkg_installed "$WEBUIX_PKG" && try_start_webui "$WEBUIX_ACTIVITY" MOD_ID; then
        echo "[HollowX] Opened WebUI via WebUI-X"
        return 0
    fi
    if is_pkg_installed "$MMRL_PKG" && try_start_webui "$MMRL_ACTIVITY" MOD_ID; then
        echo "[HollowX] Opened WebUI via MMRL"
        return 0
    fi
    echo "[HollowX] No standalone WebUI app found." >&2
    echo "[HollowX] On KernelSU or APatch, open WebUI directly from your manager app." >&2
    echo "[HollowX] Magisk has no built-in WebUI — install KsuWebUIStandalone ($KSUWEBUI_URL) or MMRL ($MMRL_URL)." >&2
    return 1
}

gen_hex() {
    _hex_len="${1:-16}"
    LC_ALL=C tr -dc "a-f0-9" < /dev/urandom | dd bs=1 count="$_hex_len" 2>/dev/null
    echo ""
}

gen_serial() {
    LC_ALL=C tr -dc "A-Z0-9" < /dev/urandom | dd bs=1 count=12 2>/dev/null
    echo ""
}

gen_mac() {
    _mac_h=$(LC_ALL=C tr -dc "a-f0-9" < /dev/urandom | dd bs=1 count=12 2>/dev/null)
    _mac_b0="$(printf "%s" "$_mac_h" | cut -c1)2"
    printf "%s:%s:%s:%s:%s:%s\n" \
        "$_mac_b0" \
        "$(printf "%s" "$_mac_h" | cut -c3-4)" \
        "$(printf "%s" "$_mac_h" | cut -c5-6)" \
        "$(printf "%s" "$_mac_h" | cut -c7-8)" \
        "$(printf "%s" "$_mac_h" | cut -c9-10)" \
        "$(printf "%s" "$_mac_h" | cut -c11-12)"
}

gen_uuid() {
    _uuid_h=$(LC_ALL=C tr -dc "a-f0-9" < /dev/urandom | dd bs=1 count=32 2>/dev/null)
    printf "%s-%s-4%s-a%s-%s\n" \
        "$(printf "%s" "$_uuid_h" | cut -c1-8)" \
        "$(printf "%s" "$_uuid_h" | cut -c9-12)" \
        "$(printf "%s" "$_uuid_h" | cut -c14-16)" \
        "$(printf "%s" "$_uuid_h" | cut -c18-20)" \
        "$(printf "%s" "$_uuid_h" | cut -c21-32)"
}

cmd_status() {
    _st_sm="false"
    _st_dis="false"
    _st_cfg="missing"
    [ -f "$SAFE_MODE_FILE" ] && _st_sm="true"
    [ -f "${MODDIR}/disable" ] && _st_dis="true"
    [ -f "$CONFIG_FILE" ] && _st_cfg="$CONFIG_FILE"
    echo "[HollowX] Status:"
    echo "  Module Dir : $MODDIR (disabled=$_st_dis)"
    echo "  Config     : $_st_cfg"
    echo "  Safe Mode  : $_st_sm"
    if [ -f "${MODDIR}/common/ssaid.sh" ]; then
        echo "  SSAID      : $(sh "${MODDIR}/common/ssaid.sh" status 2>/dev/null)"
    fi
}

cmd_safe_mode() {
    case "$1" in
        clear)
            rm -f "$SAFE_MODE_FILE" "${STATE_DIR}/boot_attempts" 2>/dev/null
            echo "[HollowX] Safe mode cleared. Reboot or re-apply stealth props."
            ;;
        *)
            if [ -f "$SAFE_MODE_FILE" ]; then
                echo "safe_mode=1 (active)"
            else
                echo "safe_mode=0 (normal)"
            fi
            ;;
    esac
}

cmd_logs() {
    _cl_lines="${2:-80}"
    case "$_cl_lines" in
        ''|*[!0-9]*) _cl_lines=80 ;;
    esac
    if [ "$_cl_lines" -lt 1 ]; then
        _cl_lines=1
    elif [ "$_cl_lines" -gt 1000 ]; then
        _cl_lines=1000
    fi
    case "$1" in
        boot|guard|ssaid)
            tail -n "$_cl_lines" "$BG_LOG" 2>/dev/null || echo "[HollowX] No Boot-Guard log yet"
            ;;
        *)
            tail -n "$_cl_lines" "$MAIN_LOG" 2>/dev/null || echo "[HollowX] No HollowX main log yet"
            ;;
    esac
}

case "$1" in
    status) cmd_status ;;
    open-webui) cmd_open_webui ;;
    stealth) shift; exec sh "${MODDIR}/common/stealth.sh" "$@" ;;
    ssaid) shift; exec sh "${MODDIR}/common/ssaid.sh" "$@" ;;
    safe-mode) cmd_safe_mode "$2" ;;
    logs) cmd_logs "$2" "$3" ;;
    gen-id) gen_hex 16 ;;
    gen-hex) gen_hex "${2:-16}" ;;
    gen-serial) gen_serial ;;
    gen-mac) gen_mac ;;
    gen-uuid) gen_uuid ;;
    *)
        echo "Usage: hollowx {status|open-webui|stealth|ssaid|safe-mode [clear]|logs [main|boot] [lines]|gen-id|gen-hex [n]|gen-serial|gen-mac|gen-uuid}"
        exit 1
        ;;
esac
