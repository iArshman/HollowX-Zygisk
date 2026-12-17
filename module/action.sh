#!/system/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
MODDIR="${0%/*}"
[ -f "${MODDIR}/common/hollowx.sh" ] || MODDIR="/data/adb/modules/hollowx"
exec sh "${MODDIR}/common/hollowx.sh" open-webui
