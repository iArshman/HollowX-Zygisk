import { execCommand } from './ksu'

export interface RealHardwareInfo {
  model: string
  brand: string
  device: string
  androidVersion: string
  securityPatch: string
  fingerprint: string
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
      model: 'OnePlus 12',
      brand: 'OnePlus',
      device: 'OP595DL1',
      androidVersion: '14',
      securityPatch: '2025-11-05',
      fingerprint: 'OnePlus/CPH2581/OP595DL1:14/UKQ1.230924.001/T.198a3f2_1:user/release-keys',
      androidId: '9f2b14c8d70e3a51',
    }
    return cachedHardware
  }

  try {
    const out = await execCommand(
      [
        'printf "%s\\n" "$(getprop ro.product.model)"',
        'printf "%s\\n" "$(getprop ro.product.brand)"',
        'printf "%s\\n" "$(getprop ro.product.device)"',
        'printf "%s\\n" "$(getprop ro.build.version.release)"',
        'printf "%s\\n" "$(getprop ro.build.version.security_patch)"',
        'printf "%s\\n" "$(getprop ro.build.fingerprint)"',
        'printf "%s\\n" "$(settings get secure android_id 2>/dev/null || echo unavailable)"',
      ].join('; ')
    )
    const lines = out.split(/\r?\n/).map((s) => s.trim())
    cachedHardware = {
      model: lines[0] || 'Unknown',
      brand: lines[1] || 'Unknown',
      device: lines[2] || 'Unknown',
      androidVersion: lines[3] || '?',
      securityPatch: lines[4] || 'Unknown',
      fingerprint: lines[5] || 'Unavailable',
      androidId: lines[6] || 'Unavailable',
    }
  } catch {
    cachedHardware = {
      model: 'Unknown',
      brand: 'Unknown',
      device: 'Unknown',
      androidVersion: '?',
      securityPatch: 'Unknown',
      fingerprint: 'Unavailable',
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
