#!/system/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# HollowX Stealth & Anti-Detection Property Controller (Safe-Mode & Backup/Revert Aware)

MODDIR="${0%/*}/.."
BASE_DIR="/data/adb/hollowx"
CONFIG_FILE="${BASE_DIR}/config/config.toml"
STATE_DIR="${BASE_DIR}/state"
SAFE_MODE_FILE="${STATE_DIR}/safe_mode"
BACKUP_FILE="${STATE_DIR}/stealth_backup.conf"
BG_LOG_FILE="${BASE_DIR}/ssaid_bootguard.log"

mkdir -p "$STATE_DIR" 2>/dev/null
chmod 700 "$STATE_DIR" 2>/dev/null

stealth_log() {
    printf "[%s] [stealth] %s\n" "$(date "+%Y-%m-%d %H:%M:%S" 2>/dev/null || echo boot)" "$1" >> "$BG_LOG_FILE" 2>/dev/null
    chmod 600 "$BG_LOG_FILE" 2>/dev/null
}

find_resetprop() {
    for bin in /data/adb/ksu/bin/resetprop /data/adb/ap/bin/resetprop /data/adb/magisk/resetprop "$(command -v resetprop 2>/dev/null)"; do
        if [ -n "$bin" ] && [ -x "$bin" ]; then
            printf "%s" "$bin"
            return 0
        fi
    done
    return 1
}

RESETPROP_BIN="$(find_resetprop)"

backup_prop_once() {
    local cat="$1" prop="$2" cur
    [ -f "$BACKUP_FILE" ] || { : > "$BACKUP_FILE"; chmod 600 "$BACKUP_FILE" 2>/dev/null; }
    if grep -qF "|${prop}|" "$BACKUP_FILE" 2>/dev/null; then
        return 0
    fi
    cur=$(getprop "$prop" 2>/dev/null)
    if [ -z "$cur" ]; then
        printf "%s|%s|__ABSENT__\n" "$cat" "$prop" >> "$BACKUP_FILE"
    else
        printf "%s|%s|%s\n" "$cat" "$prop" "$cur" >> "$BACKUP_FILE"
    fi
}

set_prop() {
    local cat="$1" prop="$2" val="$3"
    [ -n "$RESETPROP_BIN" ] || return 0
    backup_prop_once "$cat" "$prop"
    "$RESETPROP_BIN" -n "$prop" "$val" 2>/dev/null || "$RESETPROP_BIN" "$prop" "$val" 2>/dev/null
}

revert_category() {
    local target_cat="$1" tmp line cat prop val
    [ -n "$RESETPROP_BIN" ] || return 0
    [ -f "$BACKUP_FILE" ] || return 0
    tmp="${BACKUP_FILE}.tmp.$$"
    : > "$tmp"
    while IFS="|" read -r cat prop val || [ -n "$cat" ]; do
        [ -n "$cat" ] && [ -n "$prop" ] || continue
        if [ "$target_cat" = "all" ] || [ "$cat" = "$target_cat" ]; then
            if [ "$val" = "__ABSENT__" ]; then
                "$RESETPROP_BIN" --delete "$prop" 2>/dev/null || true
            else
                "$RESETPROP_BIN" -n "$prop" "$val" 2>/dev/null || "$RESETPROP_BIN" "$prop" "$val" 2>/dev/null
            fi
        else
            printf "%s|%s|%s\n" "$cat" "$prop" "$val" >> "$tmp"
        fi
    done < "$BACKUP_FILE"
    mv -f "$tmp" "$BACKUP_FILE"
    chmod 600 "$BACKUP_FILE" 2>/dev/null
}

read_bool() {
    [ -f "$CONFIG_FILE" ] || { echo "false"; return 0; }
    local line
    line=$(sed "/^[[:space:]]*\[/q" "$CONFIG_FILE" 2>/dev/null | grep -E "^[[:space:]]*$1[[:space:]]*=" | head -n 1)
    case "$line" in
        *true*) echo "true" ;;
        *) echo "false" ;;
    esac
}

apply_boot_state() {
    set_prop boot_state ro.boot.verifiedbootstate green
    set_prop boot_state ro.boot.vbmeta.device_state locked
    set_prop boot_state ro.secureboot.lockstate locked
    set_prop boot_state ro.boot.flash.locked 1
    set_prop boot_state ro.boot.veritymode enforcing
    set_prop boot_state sys.oem_unlock_allowed 0
    set_prop boot_state ro.oem_unlock_supported 0
    set_prop boot_state ro.boot.warranty_bit 0
    set_prop boot_state ro.warranty_bit 0
    set_prop boot_state ro.crypto.state encrypted
    set_prop boot_state vendor.boot.vbmeta.device_state locked
    set_prop boot_state vendor.boot.verifiedbootstate green
}

apply_selinux() {
    set_prop selinux ro.boot.selinux enforcing
    set_prop selinux ro.build.selinux 1
    set_prop selinux persist.selinux.enforcing 1
    set_prop selinux ro.boot.mode normal
    set_prop selinux ro.bootmode normal
    set_prop selinux ro.boot.bootmode normal
    set_prop selinux vendor.bootmode normal
}

apply_adb_usb() {
    set_prop adb_usb init.svc.adbd stopped
    set_prop adb_usb ro.adb.secure 1
    set_prop adb_usb persist.service.adb.enable 0
    set_prop adb_usb sys.usb.state mtp
    set_prop adb_usb sys.usb.config mtp
    set_prop adb_usb persist.sys.usb.config mtp
    set_prop adb_usb sys.usb.ffs.ready 0
}

apply_anti_emulator() {
    set_prop anti_emulator ro.debuggable 0
    set_prop anti_emulator ro.kernel.qemu 0
    set_prop anti_emulator ro.boot.qemu 0
    set_prop anti_emulator ro.kernel.android.qemud 0
    set_prop anti_emulator ro.hardware.virtual_device 0
}

case "$1" in
    apply)
        if [ -f "$SAFE_MODE_FILE" ]; then
            stealth_log "Safe mode active - skipping stealth prop apply"
            exit 0
        fi
        [ -n "$RESETPROP_BIN" ] || exit 0
        if [ "$(read_bool stealth_boot_state)" = "true" ]; then
            apply_boot_state
        else
            revert_category boot_state
        fi
        if [ "$(read_bool stealth_selinux)" = "true" ]; then
            apply_selinux
        else
            revert_category selinux
        fi
        if [ "$(read_bool stealth_adb_usb)" = "true" ]; then
            apply_adb_usb
        else
            revert_category adb_usb
        fi
        if [ "$(read_bool stealth_anti_emulator)" = "true" ]; then
            apply_anti_emulator
        else
            revert_category anti_emulator
        fi
        ;;
    revert)
        revert_category "${2:-all}"
        ;;
    *)
        echo "Usage: $0 {apply|revert [category|all]}" >&2
        exit 1
        ;;
esac
exit 0
