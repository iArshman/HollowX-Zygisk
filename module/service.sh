#!/system/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# HollowX Module Script
#
# Post-Boot CLI Path Setup, Safe-Mode Guarded Stealth Props & Stability Watcher (Boot-Guard)
# Adapted from DeviceSpoofLab-Magisk (MIT License, yubunus)

MODDIR="${0%/*}"
BASE_DIR="/data/adb/hollowx"
STATE_DIR="${BASE_DIR}/state"
BOOT_ATTEMPTS_FILE="${STATE_DIR}/boot_attempts"
BOOT_READY_FILE="${STATE_DIR}/boot_guard_ready"
SAFE_MODE_FILE="${STATE_DIR}/safe_mode"
LOG_FILE="${BASE_DIR}/ssaid_bootguard.log"

[ -f "${MODDIR}/disable" ] && exit 0

mkdir -p "$STATE_DIR" 2>/dev/null
chmod 755 "$STATE_DIR" 2>/dev/null

ensure_cli_in_path() {
    local LAUNCHER="${MODDIR}/system/bin/hollowx"
    [ -f "$LAUNCHER" ] || return 0
    for BIN in /data/adb/ksu/bin /data/adb/ap/bin; do
        if [ -d "$BIN" ]; then
            ln -sf "$LAUNCHER" "${BIN}/hollowx" 2>/dev/null
        fi
    done
}

ensure_cli_in_path

if [ -f "$SAFE_MODE_FILE" ]; then
    printf "[%s] [service] Safe mode active - skipping stealth.sh apply\n" "$(date "+%Y-%m-%d %H:%M:%S" 2>/dev/null || echo boot)" >> "$LOG_FILE" 2>/dev/null
elif [ -f "${MODDIR}/common/stealth.sh" ]; then
    sh "${MODDIR}/common/stealth.sh" apply >/dev/null 2>&1 &
fi

boot_snapshot() {
    printf "%s/%s" "$(pidof system_server 2>/dev/null)" "$(pidof com.android.systemui 2>/dev/null)"
}

(
    exec </dev/null >/dev/null 2>&1
    until [ "$(getprop sys.boot_completed 2>/dev/null)" = "1" ]; do
        sleep 5
    done
    touch "$BOOT_READY_FILE" 2>/dev/null
    chmod 644 "$BOOT_READY_FILE" 2>/dev/null

    SEEN_UI=0
    while :; do
        FIRST=$(boot_snapshot)
        case "$FIRST" in */?*) SEEN_UI=1 ;; esac
        STABLE=1
        N=0
        while [ "$N" -lt 10 ]; do
            sleep 3
            N=$((N + 1))
            NOW=$(boot_snapshot)
            case "$NOW" in */?*) SEEN_UI=1 ;; esac
            [ "$NOW" = "$FIRST" ] || { STABLE=0; break; }
        done
        if [ "$STABLE" -eq 1 ]; then
            case "$FIRST" in
                /*) [ -z "$(pidof init 2>/dev/null)" ] || STABLE=0 ;;
                */) [ "$SEEN_UI" -eq 0 ] || STABLE=0 ;;
            esac
        fi
        [ "$STABLE" -eq 1 ] && break
    done

    rm -f "$BOOT_ATTEMPTS_FILE" 2>/dev/null
    fsync "$STATE_DIR" 2>/dev/null || sync
    printf "[%s] [service] Boot stable - Boot-Guard counter cleared\n" "$(date "+%Y-%m-%d %H:%M:%S" 2>/dev/null || echo boot)" >> "$LOG_FILE" 2>/dev/null
) &

exit 0
