// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2025-2026 Seyud
// Device Faker: https://github.com/Seyud/device_faker
// Prop safety validation rules inspired by DeviceSpoofLab-Magisk (MIT)

import type { DeviceInfo } from '../types'

export type SafetyLevel = 'safe' | 'caution' | 'risky'

export interface SafetyFinding {
  id: string
  level: 'caution' | 'risky'
  field: string
  message: string
}

export interface SafetyReport {
  level: SafetyLevel
  findings: SafetyFinding[]
}

const RISKY_CUSTOM_PROP_PREFIXES = [
  'ro.boot.',
  'ro.crypto.',
  'ro.hardware.keystore',
  'ro.hardware.gatekeeper',
  'ro.dalvik.',
  'ro.zygote',
  'init.svc.',
  'sys.boot_',
]

const BLOCKED_GLOBAL_PROPS = new Set([
  'ro.build.version.security_patch',
  'ro.vendor.build.security_patch',
  'ro.odm.build.security_patch',
])

const ANDROID_VERSION_SDK_MAP: Record<string, number> = {
  '10': 29,
  '11': 30,
  '12': 31,
  '13': 33,
  '14': 34,
  '15': 35,
  '16': 36,
  '17': 37,
}

export function evaluateDeviceSafety(info: DeviceInfo): SafetyReport {
  const findings: SafetyFinding[] = []

  if (info.companion_resetprop) {
    findings.push({
      id: 'companion-resetprop',
      level: 'caution',
      field: 'companion_resetprop',
      message:
        'Companion resetprop modifies global system properties while the app is foregrounded. Prefer default per-process COW mode unless required.',
    })
    if (info.security_patch) {
      findings.push({
        id: 'global-security-patch',
        level: 'risky',
        field: 'security_patch',
        message:
          'Modifying security_patch with global companion resetprop can break Play Integrity / Keystore attestation.',
      })
    }
  }

  if (info.fingerprint) {
    const fp = info.fingerprint.trim()
    const match =
      /^([^/\s]+)\/([^/\s]+)\/([^:\s]+):([^/\s]+)\/([^/\s]+)\/([^:\s]+):([^/\s]+)\/([^\s]+)$/.exec(
        fp
      )
    if (!match) {
      findings.push({
        id: 'malformed-fingerprint',
        level: 'caution',
        field: 'fingerprint',
        message:
          'Build fingerprint does not match standard Android format (brand/product/device:release/id/incremental:type/tags).',
      })
    } else {
      const [, fpBrand, , , , , , fpType, fpTags] = match
      if (
        info.brand &&
        info.brand.trim() &&
        info.brand.trim().toLowerCase() !== fpBrand.toLowerCase()
      ) {
        findings.push({
          id: 'fingerprint-brand-mismatch',
          level: 'caution',
          field: 'brand',
          message: `Profile brand "${info.brand}" does not match fingerprint brand "${fpBrand}" — strict apps flag cross-brand fingerprints.`,
        })
      }
      if (fpType !== 'user' || fpTags.includes('test-keys') || fpTags.includes('dev-keys')) {
        findings.push({
          id: 'fingerprint-non-release',
          level: 'caution',
          field: 'fingerprint',
          message: `Fingerprint uses "${fpType}/${fpTags}" instead of "user/release-keys", which triggers custom-ROM detection.`,
        })
      }
    }
  }

  if (
    info.android_version &&
    typeof info.sdk_int === 'number' &&
    ANDROID_VERSION_SDK_MAP[info.android_version.trim()]
  ) {
    const expected = ANDROID_VERSION_SDK_MAP[info.android_version.trim()]
    if (Math.abs(info.sdk_int - expected) > 1) {
      findings.push({
        id: 'sdk-version-mismatch',
        level: 'caution',
        field: 'sdk_int',
        message: `Android ${info.android_version} normally pairs with SDK ${expected} (currently ${info.sdk_int}). Mismatches can crash strict apps.`,
      })
    }
  }

  if (info.custom_props) {
    for (const key of Object.keys(info.custom_props)) {
      const k = key.trim()
      if (BLOCKED_GLOBAL_PROPS.has(k) && info.companion_resetprop) {
        findings.push({
          id: `blocked-${k}`,
          level: 'risky',
          field: k,
          message: `Custom prop "${k}" is unsafe for global resetprop and is automatically blocked by runtime Prop-Safety.`,
        })
        continue
      }
      if (RISKY_CUSTOM_PROP_PREFIXES.some((prefix) => k.startsWith(prefix))) {
        findings.push({
          id: `risky-${k}`,
          level: 'risky',
          field: k,
          message: `System/hardware prop "${k}" can cause app crashes or instability.`,
        })
      }
    }
  }

  if (
    info.wifi_mac &&
    !info.wifi_mac.includes('${RANDOM_') &&
    !/^([0-9a-f]{2}:){5}[0-9a-f]{2}$/i.test(info.wifi_mac.trim())
  ) {
    findings.push({
      id: 'invalid-wifi-mac',
      level: 'caution',
      field: 'wifi_mac',
      message: 'Wi-Fi MAC must be formatted as AA:BB:CC:DD:EE:FF or ${RANDOM_MAC}.',
    })
  }

  if (
    info.boot_id &&
    !info.boot_id.includes('${RANDOM_') &&
    !/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(info.boot_id.trim())
  ) {
    findings.push({
      id: 'invalid-boot-id',
      level: 'caution',
      field: 'boot_id',
      message: 'Boot ID should be a valid 36-char UUID or ${RANDOM_UUID}.',
    })
  }

  const hasRisky = findings.some((f) => f.level === 'risky')
  const hasCaution = findings.some((f) => f.level === 'caution')
  return {
    level: hasRisky ? 'risky' : hasCaution ? 'caution' : 'safe',
    findings,
  }
}
