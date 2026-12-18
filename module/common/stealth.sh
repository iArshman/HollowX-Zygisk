#!/system/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# HollowX Stealth & Anti-Detection Property Controller (Safe-Mode, Backup/Revert & -n Safe)

_ST_DIR="${0%/*}"
[ -f "${_ST_DIR}/prop_safety.sh" ] && . "${_ST_DIR}/prop_safety.sh"

BASE_DIR="/data/adb/hollowx"
CONFIG_FILE="${BASE_DIR}/config/config.toml"
STATE_DIR="${BASE_DIR}/state"
SAFE_MODE_FILE="${STATE_DIR}/safe_mode"
BACKUP_FILE="${STATE_DIR}/stealth_backup.conf"
BG_LOG_FILE="${BASE_DIR}/ssaid_bootguard.log"

mkdir -p "$STATE_DIR" 2>/dev/null
# Keep 755 on base and state dirs so Zygisk app processes can stat() safe_mode reliably
chmod 755 "$BASE_DIR" "$STATE_DIR" 2>/dev/null

stealth_log() {
    printf "[%s] [HollowX] [stealth] %s\n" "$(date "+%Y-%m-%d %H:%M:%S" 2>/dev/null || echo boot)" "$1" >> "$BG_LOG_FILE" 2>/dev/null
    chmod 600 "$BG_LOG_FILE" 2>/dev/null
}

find_resetprop() {
    for _rp_bin in /data/adb/ksu/bin/resetprop /data/adb/ap/bin/resetprop /data/adb/magisk/resetprop "$(command -v resetprop 2>/dev/null)"; do
        if [ -n "$_rp_bin" ] && [ -x "$_rp_bin" ]; then
            printf "%s" "$_rp_bin"
            return 0
        fi
    done
    return 1
}

RESETPROP_BIN="$(find_resetprop)"

backup_prop_once() {
    _bp_cat="$1"
    _bp_prop="$2"
    [ -f "$BACKUP_FILE" ] || { : > "$BACKUP_FILE"; chmod 600 "$BACKUP_FILE" 2>/dev/null; }
    if grep -qF "|${_bp_prop}|" "$BACKUP_FILE" 2>/dev/null; then
        return 0
    fi
    _bp_cur=$(getprop "$_bp_prop" 2>/dev/null)
    if [ -z "$_bp_cur" ]; then
        printf "%s|%s|__ABSENT__\n" "$_bp_cat" "$_bp_prop" >> "$BACKUP_FILE"
    else
        printf "%s|%s|%s\n" "$_bp_cat" "$_bp_prop" "$_bp_cur" >> "$BACKUP_FILE"
    fi
}

# Use -n (in-memory prop_area write without property_service triggers / persistent disk writes).
# NEVER fall back to bare resetprop on persist.*, sys.*, or init.* props to prevent permanent
# ADB/USB lockout across reboots.
write_prop_safe() {
    _wp_prop="$1"
    _wp_val="$2"
    [ -n "$RESETPROP_BIN" ] || return 0
    if "$RESETPROP_BIN" -n "$_wp_prop" "$_wp_val" 2>/dev/null; then
        return 0
    fi
    case "$_wp_prop" in
        ro.*|vendor.boot.*)
            "$RESETPROP_BIN" "$_wp_prop" "$_wp_val" 2>/dev/null
            ;;
        *)
            return 0
            ;;
    esac
}

delete_prop_safe() {
    _dp_prop="$1"
    [ -n "$RESETPROP_BIN" ] || return 0
    "$RESETPROP_BIN" -n --delete "$_dp_prop" 2>/dev/null \
        || "$RESETPROP_BIN" -n -d "$_dp_prop" 2>/dev/null \
        || "$RESETPROP_BIN" --delete "$_dp_prop" 2>/dev/null \
        || "$RESETPROP_BIN" -d "$_dp_prop" 2>/dev/null \
        || true
}

set_prop() {
    _sp_cat="$1"
    _sp_prop="$2"
    _sp_val="$3"
    [ -n "$RESETPROP_BIN" ] || return 0
    backup_prop_once "$_sp_cat" "$_sp_prop"
    write_prop_safe "$_sp_prop" "$_sp_val"
}

delete_prop_if_present() {
    _dip_cat="$1"
    _dip_prop="$2"
    [ -n "$RESETPROP_BIN" ] || return 0
    _dip_cur=$(getprop "$_dip_prop" 2>/dev/null)
    [ -n "$_dip_cur" ] || return 0
    backup_prop_once "$_dip_cat" "$_dip_prop"
    delete_prop_safe "$_dip_prop"
}

revert_category() {
    _rc_target="$1"
    [ -n "$RESETPROP_BIN" ] || return 0
    [ -f "$BACKUP_FILE" ] || return 0
    _rc_tmp="${BACKUP_FILE}.tmp.$$"
    : > "$_rc_tmp"
    while IFS="|" read -r _rc_cat _rc_prop _rc_val || [ -n "$_rc_cat" ]; do
        if [ -z "$_rc_cat" ] || [ -z "$_rc_prop" ]; then continue; fi
        if [ "$_rc_target" = "all" ] || [ "$_rc_cat" = "$_rc_target" ]; then
            if [ "$_rc_val" = "__ABSENT__" ]; then
                delete_prop_safe "$_rc_prop"
            else
                write_prop_safe "$_rc_prop" "$_rc_val"
            fi
        else
            printf "%s|%s|%s\n" "$_rc_cat" "$_rc_prop" "$_rc_val" >> "$_rc_tmp"
        fi
    done < "$BACKUP_FILE"
    mv -f "$_rc_tmp" "$BACKUP_FILE"
    chmod 600 "$BACKUP_FILE" 2>/dev/null
}

read_bool() {
    [ -f "$CONFIG_FILE" ] || { echo "false"; return 0; }
    _rb_val=$(sed '/^[[:space:]]*\[/q' "$CONFIG_FILE" 2>/dev/null \
        | sed 's/#.*$//' \
        | grep -E "^[[:space:]]*$1[[:space:]]*=" \
        | head -n 1 \
        | sed 's/^[^=]*=//' \
        | tr -d ' \t\r\n')
    if [ "$_rb_val" = "true" ]; then
        echo "true"
    else
        echo "false"
    fi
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
    if [ "$(getprop ro.crypto.state 2>/dev/null)" != "encrypted" ] \
        && command -v unsafe_props_allowed >/dev/null 2>&1 \
        && unsafe_props_allowed; then
        set_prop boot_state ro.crypto.state encrypted
    fi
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
    set_prop anti_emulator ro.secure 1
    set_prop anti_emulator ro.kernel.qemu 0
    set_prop anti_emulator ro.boot.qemu 0
    set_prop anti_emulator ro.kernel.android.qemud 0
    set_prop anti_emulator ro.hardware.virtual_device 0

    # Normalize custom ROM userdebug/eng & test-keys global props
    case "$(getprop ro.build.type 2>/dev/null)" in
        userdebug|eng) set_prop anti_emulator ro.build.type user ;;
    esac
    case "$(getprop ro.build.tags 2>/dev/null)" in
        *test-keys*|*dev-keys*) set_prop anti_emulator ro.build.tags release-keys ;;
    esac

    # Strip Custom ROM signature props if present (backed up & live-restored on toggle OFF)
    for rom_prop in \
        ro.lineage.version \
        ro.lineage.build.version \
        ro.lineage.display.version \
        ro.lineage.device \
        ro.modversion \
        ro.crdroid.version \
        ro.crdroid.display.version \
        ro.evolution.version \
        ro.pixelexperience.version \
        ro.arrow.version \
        ro.custom.version \
        ro.rom.version \
        ro.derp.version \
        ro.cherish.version \
        ro.rising.version \
        ro.nameless.version \
        ro.yaap.version
    do
        delete_prop_if_present anti_emulator "$rom_prop"
    done
}

case "$1" in
    apply-early)
        if [ -f "$SAFE_MODE_FILE" ]; then
            stealth_log "Safe mode active - skipping early stealth apply"
            exit 0
        fi
        [ -n "$RESETPROP_BIN" ] || exit 0
        [ "$(read_bool stealth_boot_state)" = "true" ] && apply_boot_state
        [ "$(read_bool stealth_selinux)" = "true" ] && apply_selinux
        [ "$(read_bool stealth_anti_emulator)" = "true" ] && apply_anti_emulator
        ;;
    apply-late)
        if [ -f "$SAFE_MODE_FILE" ]; then
            stealth_log "Safe mode active - skipping late stealth apply"
            exit 0
        fi
        [ -n "$RESETPROP_BIN" ] || exit 0
        [ "$(read_bool stealth_adb_usb)" = "true" ] && apply_adb_usb
        [ "$(read_bool stealth_boot_state)" = "true" ] && set_prop boot_state sys.oem_unlock_allowed 0
        ;;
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
        echo "Usage: $0 {apply-early|apply-late|apply|revert [category|all]}" >&2
        exit 1
        ;;
esac
exit 0
