#!/system/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (c) 2025-2026 Seyud
# Device Faker: https://github.com/Seyud/device_faker

MODDIR="${0%/*}"

# Restore original per-app Android IDs (SSAID) before wiping data directory
if [ -f "${MODDIR}/common/ssaid.sh" ]; then
    sh "${MODDIR}/common/ssaid.sh" boot-revert 2>/dev/null
fi

rm -rf /data/adb/device_faker
