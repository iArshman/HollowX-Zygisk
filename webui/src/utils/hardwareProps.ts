import { execCommand } from './ksu'

export interface RealHardwareInfo {
  model: string
  brand: string
  manufacturer: string
  device: string
  name: string
  fingerprint: string
  vendorFingerprint: string
  buildId: string
  securityPatch: string
  serial: string
  socPlatform: string
  hardware: string
  androidVersion: string
  sdkInt: string
  androidId: string
}

let cachedHardware: RealHardwareInfo | null = null

function shellQuote(val: string): string {
  return `'${val.replace(/'/g, "'\\''")}'`
}

const HARDWARE_ORIG_PATH = '/data/adb/hollowx/state/hardware_orig.conf'

function parseOrigConf(raw: string): Record<string, string> {
  const map: Record<string, string> = {}
  for (const line of raw.split(/\r?\n/)) {
    const idx = line.indexOf('=')
    if (idx <= 0) continue
    const key = line.slice(0, idx).trim()
    const val = line.slice(idx + 1).trim()
    if (key && val) map[key] = val
  }
  return map
}

export async function readRealHardwareInfo(): Promise<RealHardwareInfo> {
  if (cachedHardware) return cachedHardware

  if (import.meta.env?.DEV) {
    cachedHardware = {
      model: 'CPH2645',
      brand: 'OnePlus',
      manufacturer: 'OnePlus',
      device: 'OP5D3BL1',
      name: 'CPH2645',
      fingerprint:
        'OnePlus/CPH2645/OP5D3BL1:15/UKQ1.231108.001/V.R4T3.220ef38-2f6786-311918:user/release-keys',
      vendorFingerprint:
        'OnePlus/CPH2645/OP5D3BL1:15/UKQ1.231108.001/V.R4T3.220ef38-2f6786-311918:user/release-keys',
      buildId: 'UKQ1.231108.001',
      securityPatch: '2026-11-05',
      serial: '3B15B701GQT00000',
      socPlatform: 'pineapple',
      hardware: 'qcom',
      androidVersion: '15',
      sdkInt: '35',
      androidId: '9f2b14c8d70e3a51',
    }
    return cachedHardware
  }

  let snap: Record<string, string> = {}
  try {
    const snapOut = await execCommand(
      `[ -r ${shellQuote(HARDWARE_ORIG_PATH)} ] && cat ${shellQuote(HARDWARE_ORIG_PATH)} || true`
    )
    if (snapOut.trim()) {
      snap = parseOrigConf(snapOut)
    }
  } catch {
    snap = {}
  }

  try {
    const out = await execCommand(
      [
        'printf "%s\\n" "$(getprop ro.product.model)"',
        'printf "%s\\n" "$(getprop ro.product.brand)"',
        'printf "%s\\n" "$(getprop ro.product.manufacturer)"',
        'printf "%s\\n" "$(getprop ro.product.device)"',
        'printf "%s\\n" "$(getprop ro.product.name)"',
        'printf "%s\\n" "$(getprop ro.build.fingerprint)"',
        'printf "%s\\n" "$(getprop ro.vendor.build.fingerprint)"',
        'printf "%s\\n" "$(getprop ro.build.id)"',
        'printf "%s\\n" "$(getprop ro.build.version.security_patch)"',
        'printf "%s\\n" "$(getprop ro.serialno)"',
        'printf "%s\\n" "$(getprop ro.board.platform)"',
        'printf "%s\\n" "$(getprop ro.hardware)"',
        'printf "%s\\n" "$(getprop ro.build.version.release)"',
        'printf "%s\\n" "$(getprop ro.build.version.sdk)"',
        'printf "%s\\n" "$(settings get secure android_id 2>/dev/null || echo unavailable)"',
      ].join('; ')
    )
    const lines = out.split(/\r?\n/).map((s) => s.trim())
    const fp = snap.FINGERPRINT || lines[5] || 'Unavailable'
    cachedHardware = {
      model: snap.MODEL || lines[0] || 'Unknown',
      brand: snap.BRAND || lines[1] || 'Unknown',
      manufacturer: snap.MANUFACTURER || lines[2] || 'Unknown',
      device: snap.DEVICE || lines[3] || 'Unknown',
      name: snap.NAME || lines[4] || 'Unknown',
      fingerprint: fp,
      vendorFingerprint: snap.VENDOR_FINGERPRINT || lines[6] || fp,
      buildId: snap.BUILD_ID || lines[7] || 'Unknown',
      securityPatch: snap.SECURITY_PATCH || lines[8] || 'Unknown',
      serial: snap.SERIAL || lines[9] || 'Unknown',
      socPlatform: snap.SOC_PLATFORM || lines[10] || 'Unknown',
      hardware: snap.HARDWARE || lines[11] || 'Unknown',
      androidVersion: snap.ANDROID_VERSION || lines[12] || '?',
      sdkInt: snap.SDK_INT || lines[13] || '?',
      androidId: lines[14] || 'Unavailable',
    }
  } catch {
    cachedHardware = {
      model: snap.MODEL || 'Unknown',
      brand: snap.BRAND || 'Unknown',
      manufacturer: snap.MANUFACTURER || 'Unknown',
      device: snap.DEVICE || 'Unknown',
      name: snap.NAME || 'Unknown',
      fingerprint: snap.FINGERPRINT || 'Unavailable',
      vendorFingerprint: snap.VENDOR_FINGERPRINT || snap.FINGERPRINT || 'Unavailable',
      buildId: snap.BUILD_ID || 'Unknown',
      securityPatch: snap.SECURITY_PATCH || 'Unknown',
      serial: snap.SERIAL || 'Unknown',
      socPlatform: snap.SOC_PLATFORM || 'Unknown',
      hardware: snap.HARDWARE || 'Unknown',
      androidVersion: snap.ANDROID_VERSION || '?',
      sdkInt: snap.SDK_INT || '?',
      androidId: 'Unavailable',
    }
  }

  return cachedHardware
}

export async function relaunchPackage(packageName: string): Promise<void> {
  const bare = packageName.split('@')[0].trim()
  if (!/^[a-zA-Z0-9_]+(\.[a-zA-Z0-9_]+)+$/.test(bare)) return
  if (import.meta.env?.DEV) return
  await execCommand(
    `am force-stop ${shellQuote(bare)} && monkey -p ${shellQuote(bare)} -c android.intent.category.LAUNCHER 1 >/dev/null 2>&1`
  )
}

export async function rebootAndroidDevice(): Promise<void> {
  if (import.meta.env?.DEV) return
  await execCommand('svc power reboot || reboot')
}
