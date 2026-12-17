#!/system/bin/sh
# HollowX Installer Script

check_zygisk() {
    # 1. Check standalone Zygisk modules (ZygiskNext / ReZygisk / NeoZygisk)
    if find /data/adb/modules /data/adb/modules_update /data/adb/ksu/lib /data/adb/ap/lib \
        \( -name "libzygisk.so" -o -name "libzygisk64.so" \) 2>/dev/null | grep -q .; then
        return 0
    fi

    # 2. Check built-in Magisk Zygisk
    if command -v magisk >/dev/null 2>&1 || [ -d /data/adb/magisk ]; then
        local MAGISK_BIN
        MAGISK_BIN=$(command -v magisk 2>/dev/null || echo "/data/adb/magisk/magisk64")
        if [ -x "$MAGISK_BIN" ]; then
            local ZYGISK_ON
            ZYGISK_ON=$("$MAGISK_BIN" --sqlite "SELECT value FROM settings WHERE key='zygisk';" 2>/dev/null | sed 's/value=//g' | tr -dc '0-9')
            if [ "$ZYGISK_ON" = "1" ]; then
                return 0
            fi
            ui_print "! Warning: Magisk detected, but built-in Zygisk appears disabled."
            ui_print "! Enable Zygisk in Magisk Manager settings (or install ZygiskNext / ReZygisk) and reboot."
            return 0
        fi
    fi

    abort "! No Zygisk implementation found. Enable built-in Magisk Zygisk or install ZygiskNext / ReZygisk."
}

check_zygisk

BASE_DIR="/data/adb/hollowx"
CONFIG_DIR="${BASE_DIR}/config"
CONFIG_FILE="${CONFIG_DIR}/config.toml"

ui_print "- Installing HollowX v2.0.2"

mkdir -p "$CONFIG_DIR" "${BASE_DIR}/state" "${BASE_DIR}/logs"
chmod 755 "$BASE_DIR" "$CONFIG_DIR"
chmod 755 "${BASE_DIR}/state"

if [ ! -f "$CONFIG_FILE" ]; then
    cp -f "$MODPATH/config.toml" "$CONFIG_FILE"
    chmod 644 "$CONFIG_FILE"
else
    ui_print "- Keeping existing HollowX configuration"
fi
rm -f "$MODPATH/config.toml"

if [ -d "$MODPATH/common" ]; then
    chmod 0755 "$MODPATH/common"/*.sh 2>/dev/null
fi
chmod 0755 "$MODPATH/action.sh" "$MODPATH/post-fs-data.sh" "$MODPATH/service.sh" "$MODPATH/uninstall.sh" 2>/dev/null
[ -f "$MODPATH/system/bin/hollowx" ] && chmod 0755 "$MODPATH/system/bin/hollowx" 2>/dev/null

ui_print "- Config: $CONFIG_FILE"
ui_print "- CLI: hollowx status | open-webui | safe-mode"
ui_print "- WebUI: Built-in on KernelSU / APatch; on Magisk use Action button or KsuWebUIStandalone"
ui_print "- Installation complete!"
