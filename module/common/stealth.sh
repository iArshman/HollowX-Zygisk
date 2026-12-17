#!/system/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# HollowX Stealth & Anti-Detection Property Controller

CONFIG_FILE="/data/adb/hollowx/config/config.toml"

find_resetprop() {
    for bin in /data/adb/ksu/bin/resetprop /data/adb/ap/bin/resetprop /data/adb/magisk/resetprop "$(command -v resetprop 2>/dev/null)"; do
        if [ -n "$bin" ] && [ -x "$bin" ]; then
            printf '%s' "$bin"
            return 0
        fi
    done
    return 1
}

RESETPROP_BIN="$(find_resetprop)"

set_prop() {
    [ -n "$RESETPROP_BIN" ] || return 0
    "$RESETPROP_BIN" -n "$1" "$2" 2>/dev/null || "$RESETPROP_BIN" "$1" "$2" 2>/dev/null
}

read_bool() {
    [ -f "$CONFIG_FILE" ] || { echo "false"; return 0; }
    local line
    line=$(sed '/^[[:space:]]*\[/q' "$CONFIG_FILE" 2>/dev/null | grep -E "^[[:space:]]*$1[[:space:]]*=" | head -n 1)
    case "$line" in
        *true*) echo "true" ;;
        *) echo "false" ;;
    esac
}

apply_boot_state() {
    set_prop ro.boot.verifiedbootstate green
    set_prop ro.boot.vbmeta.device_state locked
    set_prop ro.secureboot.lockstate locked
    set_prop ro.boot.flash.locked 1
    set_prop ro.boot.veritymode enforcing
    set_prop sys.oem_unlock_allowed 0
    set_prop ro.oem_unlock_supported 0
    set_prop ro.boot.warranty_bit 0
    set_prop ro.warranty_bit 0
    set_prop ro.crypto.state encrypted
    set_prop vendor.boot.vbmeta.device_state locked
    set_prop vendor.boot.verifiedbootstate green
}

apply_selinux() {
    set_prop ro.boot.selinux enforcing
    set_prop ro.build.selinux 1
    set_prop persist.selinux.enforcing 1
    set_prop ro.boot.mode normal
    set_prop ro.bootmode normal
    set_prop ro.boot.bootmode normal
    set_prop vendor.bootmode normal
}

apply_adb_usb() {
    set_prop init.svc.adbd stopped
    set_prop ro.adb.secure 1
    set_prop persist.service.adb.enable 0
    set_prop sys.usb.state mtp
    set_prop sys.usb.config mtp
    set_prop persist.sys.usb.config mtp
    set_prop sys.usb.ffs.ready 0
}

apply_anti_emulator() {
    set_prop ro.debuggable 0
    set_prop ro.kernel.qemu 0
    set_prop ro.boot.qemu 0
    set_prop ro.kernel.android.qemud 0
    set_prop ro.hardware.virtual_device 0
}

case "$1" in
    apply)
        [ -n "$RESETPROP_BIN" ] || exit 0
        [ "$(read_bool stealth_boot_state)" = "true" ] && apply_boot_state
        [ "$(read_bool stealth_selinux)" = "true" ] && apply_selinux
        [ "$(read_bool stealth_adb_usb)" = "true" ] && apply_adb_usb
        [ "$(read_bool stealth_anti_emulator)" = "true" ] && apply_anti_emulator
        ;;
esac

exit 0
