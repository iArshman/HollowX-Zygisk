#!/system/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# HollowX Property & Safe-Mode Guard

HOLLOWX_BASE="/data/adb/hollowx"
SAFE_MODE_FILE="${HOLLOWX_BASE}/state/safe_mode"
ALLOW_UNSAFE_FILE="${HOLLOWX_BASE}/state/allow_unsafe_props"

is_safe_mode() {
    [ -f "$SAFE_MODE_FILE" ]
}

unsafe_props_allowed() {
    [ -f "$ALLOW_UNSAFE_FILE" ]
}

is_blocked_global_prop() {
    case "$1" in
        ro.build.version.security_patch|        ro.vendor.build.security_patch|        ro.odm.build.security_patch|        ro.crypto.*|        ro.dalvik.*|        ro.zygote|        init.svc.zygote*|        sys.boot_completed|        ro.hardware.keystore|        ro.hardware.gatekeeper)
            return 0
            ;;
    esac
    return 1
}
