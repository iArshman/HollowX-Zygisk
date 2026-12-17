#!/system/bin/sh
MODDIR="${0%/*}"
if [ -f "${MODDIR}/common/ssaid.sh" ]; then
    sh "${MODDIR}/common/ssaid.sh" boot-revert 2>/dev/null
fi
if [ -f "${MODDIR}/common/stealth.sh" ]; then
    sh "${MODDIR}/common/stealth.sh" revert all 2>/dev/null
fi
rm -f /data/adb/ksu/bin/hollowx /data/adb/ap/bin/hollowx 2>/dev/null
rm -rf /data/adb/hollowx
