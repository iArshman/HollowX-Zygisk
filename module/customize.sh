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
LEGACY_CONFIG="/data/adb/device_faker/config/config.toml"

ui_print "- Installing HollowX v2.0.0"
mkdir -p "$CONFIG_DIR" "${BASE_DIR}/state" "${BASE_DIR}/logs"
chmod 755 "$BASE_DIR" "$CONFIG_DIR"

if [ ! -f "$CONFIG_FILE" ] && [ -f "$LEGACY_CONFIG" ]; then
    ui_print "- Migrating existing configuration to /data/adb/hollowx"
    cp -f "$LEGACY_CONFIG" "$CONFIG_FILE"
    chmod 644 "$CONFIG_FILE"
elif [ ! -f "$CONFIG_FILE" ]; then
    cp -f "$MODPATH/config.toml" "$CONFIG_FILE"
    chmod 644 "$CONFIG_FILE"
else
    ui_print "- Keeping existing HollowX configuration"
fi

rm -f "$MODPATH/config.toml"

if [ -f "$MODPATH/common/ssaid.sh" ]; then
    chmod 0755 "$MODPATH/common/ssaid.sh"
fi
chmod 0755 "$MODPATH/post-fs-data.sh" "$MODPATH/service.sh" "$MODPATH/uninstall.sh" 2>/dev/null

ui_print "- Config: $CONFIG_FILE"
ui_print "- Open HollowX WebUI from KernelSU / APatch / Magisk WebUI"
ui_print "- Installation complete!"
