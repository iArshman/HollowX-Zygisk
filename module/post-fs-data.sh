#!/system/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# HollowX Module Script
#
# Pre-Zygote Boot-Guard & Per-App SSAID Reconciliation
# Boot-Guard concept adapted from DeviceSpoofLab-Magisk (MIT License, yubunus)

MODDIR="${0%/*}"
BASE_DIR="/data/adb/hollowx"
STATE_DIR="${BASE_DIR}/state"
BOOT_ATTEMPTS_FILE="${STATE_DIR}/boot_attempts"
BOOT_READY_FILE="${STATE_DIR}/boot_guard_ready"
BOOT_GUARD_OFF_FILE="${STATE_DIR}/boot_guard_off"
SAFE_MODE_FILE="${STATE_DIR}/safe_mode"
STEALTH_BACKUP_FILE="${STATE_DIR}/stealth_backup.conf"
LOG_FILE="${BASE_DIR}/ssaid_bootguard.log"

mkdir -p "$STATE_DIR" 2>/dev/null
chmod 700 "$STATE_DIR" 2>/dev/null

# Fresh boot resets runtime stealth backup snapshot so backups capture pristine props
rm -f "$STEALTH_BACKUP_FILE" 2>/dev/null

bg_log() {
    printf "[%s] [post-fs-data] %s\n" "$(date "+%Y-%m-%d %H:%M:%S" 2>/dev/null || echo boot)" "$1" >> "$LOG_FILE" 2>/dev/null
    chmod 600 "$LOG_FILE" 2>/dev/null
}

check_boot_guard() {
    [ -f "$BOOT_GUARD_OFF_FILE" ] && return 0
    [ -f "$BOOT_READY_FILE" ] || return 0

    local COUNT=0
    if [ -f "$BOOT_ATTEMPTS_FILE" ]; then
        COUNT=$(cat "$BOOT_ATTEMPTS_FILE" 2>/dev/null | tr -dc "0-9")
        [ -n "$COUNT" ] || COUNT=0
    fi

    if [ "$COUNT" -ge 2 ]; then
        touch "$SAFE_MODE_FILE" 2>/dev/null
        chmod 600 "$SAFE_MODE_FILE" 2>/dev/null
        rm -f "$BOOT_ATTEMPTS_FILE" 2>/dev/null
        bg_log "Boot-Guard triggered after ${COUNT} incomplete boots: entered safe_mode (SSAID, stealth props & Zygisk spoofing paused)"
        return 1
    fi

    echo $((COUNT + 1)) > "$BOOT_ATTEMPTS_FILE" 2>/dev/null
    fsync "$BOOT_ATTEMPTS_FILE" 2>/dev/null || sync
    return 0
}

if [ -f "${MODDIR}/disable" ]; then
    bg_log "Module disabled - reverting any applied SSAIDs"
    sh "${MODDIR}/common/ssaid.sh" boot-revert 2>/dev/null
    exit 0
fi

if ! check_boot_guard; then
    sh "${MODDIR}/common/ssaid.sh" boot-revert 2>/dev/null
    exit 0
fi

if [ -f "${MODDIR}/common/ssaid.sh" ]; then
    sh "${MODDIR}/common/ssaid.sh" boot-reconcile 2>/dev/null
fi

exit 0
