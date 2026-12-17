#!/system/bin/sh
# HollowX Installer Script

check_zygisk() {
    if find /data/adb/modules /data/adb/modules_update /data/adb/ksu/lib \( -name "libzygisk.so" -o -name "libzygisk64.so" \) 2>/dev/null | grep -q .; then
        return 0
    fi
    abort "! No Zygisk implementation found. Please install ZygiskNext or ReZygisk."
}

check_zygisk

BASE_DIR="/data/adb/hollowx"
CONFIG_DIR="${BASE_DIR}/config"
CONFIG_FILE="${CONFIG_DIR}/config.toml"

ui_print "- Installing HollowX v2.0.0"

mkdir -p "$CONFIG_DIR" "${BASE_DIR}/state" "${BASE_DIR}/logs"
chmod 755 "$BASE_DIR" "$CONFIG_DIR"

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
