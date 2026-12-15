#!/system/bin/sh
MODDIR="${0%/*}"

if [ -f "${MODDIR}/common/ssaid.sh" ]; then
    sh "${MODDIR}/common/ssaid.sh" boot-revert 2>/dev/null
fi

rm -rf /data/adb/hollowx
