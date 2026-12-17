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

is_pkg_installed() {
    pm path "$1" >/dev/null 2>&1
}

cmd_open_webui() {
    if is_pkg_installed "$KSUWEBUI_PKG"; then
        am start -n "$KSUWEBUI_ACTIVITY" -e id hollowx >/dev/null 2>&1 && {
            echo "Opened HollowX WebUI via KsuWebUIStandalone"
            return 0
        }
    fi
    if is_pkg_installed "$WEBUIX_PKG"; then
        am start -n "$WEBUIX_ACTIVITY" -e MOD_ID hollowx >/dev/null 2>&1 && {
            echo "Opened HollowX WebUI via WebUI-X"
            return 0
        }
    fi
    echo "HollowX WebUI helper not found (KernelSU/APatch have built-in WebUI)."
    echo "On Magisk, install KsuWebUIStandalone: $KSUWEBUI_URL"
    return 1
}

gen_hex() {
    local len="${1:-16}"
    LC_ALL=C tr -dc "a-f0-9" < /dev/urandom | dd bs=1 count="$len" 2>/dev/null
    echo ""
}

gen_serial() {
    LC_ALL=C tr -dc "A-Z0-9" < /dev/urandom | dd bs=1 count=12 2>/dev/null
    echo ""
}

gen_mac() {
    local h b0
    h=$(LC_ALL=C tr -dc "a-f0-9" < /dev/urandom | dd bs=1 count=12 2>/dev/null)
    b0="$(printf "%s" "$h" | cut -c1)2"
    printf "%s:%s:%s:%s:%s:%s\n"         "$b0"         "$(printf "%s" "$h" | cut -c3-4)"         "$(printf "%s" "$h" | cut -c5-6)"         "$(printf "%s" "$h" | cut -c7-8)"         "$(printf "%s" "$h" | cut -c9-10)"         "$(printf "%s" "$h" | cut -c11-12)"
}

gen_uuid() {
    local h
    h=$(LC_ALL=C tr -dc "a-f0-9" < /dev/urandom | dd bs=1 count=32 2>/dev/null)
    printf "%s-%s-4%s-a%s-%s\n"         "$(printf "%s" "$h" | cut -c1-8)"         "$(printf "%s" "$h" | cut -c9-12)"         "$(printf "%s" "$h" | cut -c14-16)"         "$(printf "%s" "$h" | cut -c18-20)"         "$(printf "%s" "$h" | cut -c21-32)"
}

cmd_status() {
    local sm="false" dis="false" cfg="missing"
    [ -f "$SAFE_MODE_FILE" ] && sm="true"
    [ -f "${MODDIR}/disable" ] && dis="true"
    [ -f "$CONFIG_FILE" ] && cfg="$CONFIG_FILE"
    echo "HollowX Status:"
    echo "  Module Dir : $MODDIR (disabled=$dis)"
    echo "  Config     : $cfg"
    echo "  Safe Mode  : $sm"
    if [ -f "${MODDIR}/common/ssaid.sh" ]; then
        echo "  SSAID      : $(sh "${MODDIR}/common/ssaid.sh" status 2>/dev/null)"
    fi
}

cmd_safe_mode() {
    case "$1" in
        clear)
            rm -f "$SAFE_MODE_FILE" "${STATE_DIR}/boot_attempts" 2>/dev/null
            echo "Safe mode cleared. Reboot or re-apply stealth props."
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
    case "$1" in
        boot|guard|ssaid)
            tail -n "${2:-80}" "$BG_LOG" 2>/dev/null || echo "No Boot-Guard log yet"
            ;;
        *)
            tail -n "${2:-80}" "$MAIN_LOG" 2>/dev/null || echo "No HollowX main log yet"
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
