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
    cachedHardware = {
      model: lines[0] || 'Unknown',
      brand: lines[1] || 'Unknown',
      manufacturer: lines[2] || 'Unknown',
      device: lines[3] || 'Unknown',
      name: lines[4] || 'Unknown',
      fingerprint: lines[5] || 'Unavailable',
      vendorFingerprint: lines[6] || lines[5] || 'Unavailable',
      buildId: lines[7] || 'Unknown',
      securityPatch: lines[8] || 'Unknown',
      serial: lines[9] || 'Unknown',
      socPlatform: lines[10] || 'Unknown',
      hardware: lines[11] || 'Unknown',
      androidVersion: lines[12] || '?',
      sdkInt: lines[13] || '?',
      androidId: lines[14] || 'Unavailable',
    }
  } catch {
    cachedHardware = {
      model: 'Unknown',
      brand: 'Unknown',
      manufacturer: 'Unknown',
      device: 'Unknown',
      name: 'Unknown',
      fingerprint: 'Unavailable',
      vendorFingerprint: 'Unavailable',
      buildId: 'Unknown',
      securityPatch: 'Unknown',
      serial: 'Unknown',
      socPlatform: 'Unknown',
      hardware: 'Unknown',
      androidVersion: '?',
      sdkInt: '?',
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
