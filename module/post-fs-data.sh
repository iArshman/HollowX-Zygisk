#!/system/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# HollowX Module Script
#
# Pre-Zygote Boot-Guard, Original Hardware Snapshot, Early Stealth & SSAID Reconciliation
# Boot-Guard concept adapted from DeviceSpoofLab-Magisk (MIT License, yubunus)

MODDIR="${0%/*}"
BASE_DIR="/data/adb/hollowx"
CONFIG_FILE="${BASE_DIR}/config/config.toml"
STATE_DIR="${BASE_DIR}/state"
SSAID_DIR="${BASE_DIR}/ssaid"
BOOT_ATTEMPTS_FILE="${STATE_DIR}/boot_attempts"
BOOT_READY_FILE="${STATE_DIR}/boot_guard_ready"
BOOT_GUARD_OFF_FILE="${STATE_DIR}/boot_guard_off"
SAFE_MODE_FILE="${STATE_DIR}/safe_mode"
STEALTH_BACKUP_FILE="${STATE_DIR}/stealth_backup.conf"
HW_ORIG_FILE="${STATE_DIR}/hardware_orig.conf"
LOG_FILE="${BASE_DIR}/ssaid_bootguard.log"

mkdir -p "$STATE_DIR" 2>/dev/null
# 755 on base and state dirs so app processes (Zygisk) can stat() safe_mode reliably without root
chmod 755 "$BASE_DIR" "$STATE_DIR" 2>/dev/null

# Fresh boot resets runtime stealth backup snapshot so backups capture pristine props
rm -f "$STEALTH_BACKUP_FILE" 2>/dev/null

bg_log() {
    printf "[%s] [HollowX] [post-fs-data] %s\n" "$(date "+%Y-%m-%d %H:%M:%S" 2>/dev/null || echo boot)" "$1" >> "$LOG_FILE" 2>/dev/null
    chmod 600 "$LOG_FILE" 2>/dev/null
}

snapshot_original_hardware() {
    # Capture real pre-spoof hardware properties on every boot before stealth.sh or companion runs.
    TMP="${HW_ORIG_FILE}.tmp.$$"
    {
        printf 'model=%s\n' "$(getprop ro.product.model)"
        printf 'brand=%s\n' "$(getprop ro.product.brand)"
        printf 'manufacturer=%s\n' "$(getprop ro.product.manufacturer)"
        printf 'device=%s\n' "$(getprop ro.product.device)"
        printf 'name=%s\n' "$(getprop ro.product.name)"
        printf 'fingerprint=%s\n' "$(getprop ro.build.fingerprint)"
        printf 'vendor_fingerprint=%s\n' "$(getprop ro.vendor.build.fingerprint)"
        printf 'build_id=%s\n' "$(getprop ro.build.id)"
        printf 'security_patch=%s\n' "$(getprop ro.build.version.security_patch)"
        printf 'serial=%s\n' "$(getprop ro.serialno)"
        printf 'soc_platform=%s\n' "$(getprop ro.board.platform)"
        printf 'hardware=%s\n' "$(getprop ro.hardware)"
        printf 'android_version=%s\n' "$(getprop ro.build.version.release)"
        printf 'sdk_int=%s\n' "$(getprop ro.build.version.sdk)"
    } > "$TMP" 2>/dev/null && mv -f "$TMP" "$HW_ORIG_FILE" 2>/dev/null
    chmod 644 "$HW_ORIG_FILE" 2>/dev/null
}

is_spoofing_active() {
    # 1. SSAID enabled with at least one target
    if [ -f "${SSAID_DIR}/enabled" ] && [ "$(tr -d ' \r\n' < "${SSAID_DIR}/enabled" 2>/dev/null)" = "1" ] && [ -s "${SSAID_DIR}/targets.conf" ]; then
        return 0
    fi

    [ -f "$CONFIG_FILE" ] || return 1

    # 2. Any top-level stealth_* = true (ignoring comments)
    if sed '/^[[:space:]]*\[/q' "$CONFIG_FILE" 2>/dev/null | sed 's/#.*$//' | grep -Eq '^[[:space:]]*stealth_[a-z_]+[[:space:]]*=[[:space:]]*true[[:space:]]*$'; then
        return 0
    fi

    # 3. [global] enabled = true
    if awk '
        /^[[:space:]]*\[global\][[:space:]]*(#.*)?$/ { in_global=1; next }
        /^[[:space:]]*\[/ { in_global=0 }
        in_global {
            sub(/#.*$/, "")
            if ($0 ~ /^[[:space:]]*enabled[[:space:]]*=[[:space:]]*true[[:space:]]*$/) { found=1; exit }
        }
        END { exit(found ? 0 : 1) }
    ' "$CONFIG_FILE" 2>/dev/null; then
        return 0
    fi

    # 4. Any [[apps]] entry or non-empty packages = ["..."] in templates
    if sed 's/#.*$//' "$CONFIG_FILE" 2>/dev/null | grep -Eq '^[[:space:]]*\[\[apps\]\]|^[[:space:]]*packages[[:space:]]*=[[:space:]]*\[[^]]*["'\'']'; then
        return 0
    fi

    return 1
}

check_boot_guard() {
    [ -f "$BOOT_GUARD_OFF_FILE" ] && return 0
    [ -f "$BOOT_READY_FILE" ] || return 0

    # If user already in safe_mode, keep it active until manually resumed.
    if [ -f "$SAFE_MODE_FILE" ]; then
        return 1
    fi

    # Only arm Boot-Guard when spoofing is actually active.
    if ! is_spoofing_active; then
        rm -f "$BOOT_ATTEMPTS_FILE" 2>/dev/null
        return 0
    fi

    COUNT=0
    if [ -f "$BOOT_ATTEMPTS_FILE" ]; then
        COUNT=$(tr -dc "0-9" < "$BOOT_ATTEMPTS_FILE" 2>/dev/null)
        [ -n "$COUNT" ] || COUNT=0
    fi

    if [ "$COUNT" -ge 2 ]; then
        touch "$SAFE_MODE_FILE" 2>/dev/null
        chmod 644 "$SAFE_MODE_FILE" 2>/dev/null
        rm -f "$BOOT_ATTEMPTS_FILE" 2>/dev/null
        fsync "$SAFE_MODE_FILE" 2>/dev/null || sync
        bg_log "Boot-Guard triggered after ${COUNT} incomplete boots: entered safe_mode (SSAID, stealth props & Zygisk spoofing paused)"
        return 1
    fi

    echo $((COUNT + 1)) > "$BOOT_ATTEMPTS_FILE" 2>/dev/null
    chmod 644 "$BOOT_ATTEMPTS_FILE" 2>/dev/null
    fsync "$BOOT_ATTEMPTS_FILE" 2>/dev/null || sync
    return 0
}

# Always capture genuine pre-spoof hardware properties first
snapshot_original_hardware

if [ -f "${MODDIR}/disable" ]; then
    bg_log "Module disabled - reverting any applied SSAIDs"
    sh "${MODDIR}/common/ssaid.sh" boot-revert >> "$LOG_FILE" 2>&1 || bg_log "Warning: ssaid.sh boot-revert failed"
    exit 0
fi

if ! check_boot_guard; then
    sh "${MODDIR}/common/ssaid.sh" boot-revert >> "$LOG_FILE" 2>&1 || bg_log "Warning: ssaid.sh boot-revert failed in safe_mode"
    exit 0
fi

# Apply early pre-zygote stealth props (ro.boot.*, ro.debuggable, etc.)
if [ -f "${MODDIR}/common/stealth.sh" ]; then
    sh "${MODDIR}/common/stealth.sh" apply-early >> "$LOG_FILE" 2>&1 || bg_log "Warning: stealth.sh apply-early failed"
fi

if [ -f "${MODDIR}/common/ssaid.sh" ]; then
    sh "${MODDIR}/common/ssaid.sh" boot-reconcile >> "$LOG_FILE" 2>&1 || bg_log "Warning: ssaid.sh boot-reconcile failed"
fi

exit 0
