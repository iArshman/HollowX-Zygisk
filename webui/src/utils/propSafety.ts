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

function isBlockedGlobalSecurityPatchProp(key: string): boolean {
  return key.endsWith('.build.version.security_patch') || key.endsWith('.build.security_patch')
}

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
      field: 'Compatibility Fallback',
      message:
        'Compatibility Fallback changes system-wide properties while this app is open. Leave it off unless an app requires it.',
    })
    if (info.security_patch) {
      findings.push({
        id: 'global-security-patch',
        level: 'risky',
        field: 'Security Patch',
        message:
          'Changing Security Patch with Compatibility Fallback can interfere with strict banking or system security checks.',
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
        field: 'System Fingerprint',
        message:
          'System Fingerprint format looks incomplete. Pick a phone from Popular Flagships for a verified profile.',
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
          field: 'Brand',
          message: `Profile brand "${info.brand}" does not match the fingerprint brand "${fpBrand}" — strict apps may spot the mismatch.`,
        })
      }
      if (fpType !== 'user' || fpTags.includes('test-keys') || fpTags.includes('dev-keys')) {
        findings.push({
          id: 'fingerprint-non-release',
          level: 'caution',
          field: 'System Fingerprint',
          message:
            'Fingerprint is marked as a test/debug build instead of an official release, which can look like a custom ROM.',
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
        field: 'Android Version',
        message: `Android ${info.android_version} normally pairs with SDK ${expected} (currently ${info.sdk_int}). Mismatches can crash some apps.`,
      })
    }
  }

  if (info.custom_props) {
    for (const key of Object.keys(info.custom_props)) {
      const k = key.trim()
      if (isBlockedGlobalSecurityPatchProp(k) && info.companion_resetprop) {
        findings.push({
          id: `blocked-${k}`,
          level: 'risky',
          field: k,
          message: `Custom property "${k}" is blocked automatically to keep your phone safe.`,
        })
        continue
      }
      if (RISKY_CUSTOM_PROP_PREFIXES.some((prefix) => k.startsWith(prefix))) {
        findings.push({
          id: `risky-${k}`,
          level: 'risky',
          field: k,
          message: `System property "${k}" can cause app crashes or instability.`,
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
      field: 'Wi-Fi Address',
      message: 'Wi-Fi Address should be formatted like AA:BB:CC:DD:EE:FF.',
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
      field: 'Boot ID',
      message: 'Boot ID should be a standard 36-character UUID.',
    })
  }

  const hasRisky = findings.some((f) => f.level === 'risky')
  const hasCaution = findings.some((f) => f.level === 'caution')
  return {
    level: hasRisky ? 'risky' : hasCaution ? 'caution' : 'safe',
    findings,
  }
}
