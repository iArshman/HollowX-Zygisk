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
chmod 755 "$BASE_DIR" "$STATE_DIR" 2>/dev/null

svc_log() {
    printf "[%s] [HollowX] [service] %s\n" "$(date "+%Y-%m-%d %H:%M:%S" 2>/dev/null || echo boot)" "$1" >> "$LOG_FILE" 2>/dev/null
    chmod 600 "$LOG_FILE" 2>/dev/null
}

ensure_cli_in_path() {
    LAUNCHER="${MODDIR}/system/bin/hollowx"
    [ -f "$LAUNCHER" ] || return 0
    for BIN in /data/adb/ksu/bin /data/adb/ap/bin; do
        if [ -d "$BIN" ]; then
            ln -sf "$LAUNCHER" "${BIN}/hollowx" 2>/dev/null
        fi
    done
}

ensure_cli_in_path

boot_snapshot() {
    printf "%s/%s" "$(pidof system_server 2>/dev/null)" "$(pidof com.android.systemui 2>/dev/null)"
}

(
    exec </dev/null >/dev/null 2>&1

    # Wait up to 5 minutes (60 * 5s) for sys.boot_completed=1 so this watcher cannot hang forever
    WAIT_COUNT=0
    while [ "$(getprop sys.boot_completed 2>/dev/null)" != "1" ]; do
        WAIT_COUNT=$((WAIT_COUNT + 1))
        if [ "$WAIT_COUNT" -ge 60 ]; then
            svc_log "Timed out waiting for sys.boot_completed=1 - Boot-Guard counter preserved"
            exit 0
        fi
        sleep 5
    done

    touch "$BOOT_READY_FILE" 2>/dev/null
    chmod 644 "$BOOT_READY_FILE" 2>/dev/null

    # Apply late stealth props (ADB/USB, sys.oem_unlock_allowed) only after boot completes
    if [ -f "$SAFE_MODE_FILE" ]; then
        svc_log "Safe mode active - skipping stealth.sh apply-late"
    elif [ -f "${MODDIR}/common/stealth.sh" ]; then
        sh "${MODDIR}/common/stealth.sh" apply-late >> "$LOG_FILE" 2>&1 || svc_log "Warning: stealth.sh apply-late failed"
    fi

    # Wait up to 20 stability rounds (~10 minutes max) for system_server/systemui to remain stable
    SEEN_UI=0
    ROUNDS=0
    BOOT_STABLE=0
    while [ "$ROUNDS" -lt 20 ]; do
        ROUNDS=$((ROUNDS + 1))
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
        if [ "$STABLE" -eq 1 ]; then
            BOOT_STABLE=1
            break
        fi
    done

    if [ "$BOOT_STABLE" -eq 1 ]; then
        rm -f "$BOOT_ATTEMPTS_FILE" 2>/dev/null
        fsync "$STATE_DIR" 2>/dev/null || sync
        svc_log "Boot stable - Boot-Guard counter cleared"
    else
        svc_log "Stability watcher timed out before system settled - Boot-Guard counter preserved"
    fi
) &

exit 0
