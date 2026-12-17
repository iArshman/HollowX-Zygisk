import type { CustomProps, Template } from '../types'
import { sanitizeTemplate } from './config'
import { convertPropertyTextToTemplate } from './propsToTemplate'
import { generateRandomSerial, isValidSsaid } from './offlinePresets'

export interface ParsedPersonaResult {
  name: string
  template: Template
}

function generateRandomHex(len: number): string {
  const safeLen = Math.max(1, Math.min(128, len))
  const bytes = new Uint8Array(Math.ceil(safeLen / 2))
  if (typeof crypto !== 'undefined' && typeof crypto.getRandomValues === 'function') {
    crypto.getRandomValues(bytes)
  } else {
    for (let i = 0; i < bytes.length; i += 1) {
      bytes[i] = Math.floor(Math.random() * 256)
    }
  }
  return Array.from(bytes, (b) => b.toString(16).padStart(2, '0'))
    .join('')
    .slice(0, safeLen)
}

function resolveDslTokens(raw: string): string {
  let out = raw.replace(/\$\{RANDOM_SERIAL\}/g, () => generateRandomSerial())
  out = out.replace(/\$\{RANDOM_HEX:(\d+)\}/g, (_match, n: string) => {
    const parsed = parseInt(n, 10)
    return generateRandomHex(Number.isNaN(parsed) ? 16 : parsed)
  })
  return out
}

const KNOWN_TEMPLATE_PROP_KEYS = new Set([
  'ro.product.manufacturer',
  'ro.product.system.manufacturer',
  'ro.product.vendor.manufacturer',
  'ro.product.odm.manufacturer',
  'ro.product.brand',
  'ro.product.system.brand',
  'ro.product.vendor.brand',
  'ro.product.odm.brand',
  'ro.product.model',
  'ro.product.system.model',
  'ro.product.vendor.model',
  'ro.product.odm.model',
  'ro.product.marketname',
  'ro.product.vendor.marketname',
  'ro.product.name',
  'ro.product.system.name',
  'ro.product.vendor.name',
  'ro.product.odm.name',
  'ro.product.device',
  'ro.product.system.device',
  'ro.product.vendor.device',
  'ro.product.odm.device',
  'ro.product.product',
  'ro.product.system.product',
  'ro.product.vendor.product',
  'ro.product.odm.product',
  'ro.build.fingerprint',
  'ro.system.build.fingerprint',
  'ro.vendor.build.fingerprint',
  'ro.product.build.fingerprint',
  'ro.build.id',
  'ro.system.build.id',
  'ro.vendor.build.id',
  'ro.product.build.id',
  'ro.build.display.id',
  'ro.build.version.incremental',
  'ro.build.characteristics',
  'ro.system.build.characteristics',
  'ro.vendor.build.characteristics',
  'ro.product.build.characteristics',
  'ro.build.version.release',
  'ro.system.build.version.release',
  'ro.vendor.build.version.release',
  'ro.product.build.version.release',
  'ro.build.version.sdk',
  'ro.system.build.version.sdk',
  'ro.vendor.build.version.sdk',
  'ro.product.build.version.sdk',
  'ro.build.version.security_patch',
  'ro.system.build.version.security_patch',
  'ro.vendor.build.version.security_patch',
  'ro.product.build.version.security_patch',
  'ro.vendor.build.security_patch',
  'ro.hardware',
  'ro.product.board',
  'ro.board.platform',
  'ro.soc.model',
  'ro.serialno',
  'ro.boot.serialno',
  'ro.product.first_api_level',
  'ro.sf.lcd_density',
])

function parseDeviceSpoofLabPersona(
  text: string,
  fallbackName: string
): ParsedPersonaResult | null {
  const lines = text.replace(/\r/g, '').split('\n')
  const hasDslHeader = lines.some((l) => l.trim() === 'DSL_PERSONA=1')
  const hasDslSections = lines.some((l) =>
    /^\[(device_identity|build_info|identifiers|custom|android_id)\.conf\]$/.test(l.trim())
  )
  if (!hasDslHeader && !hasDslSections) {
    return null
  }

  let section = ''
  let headerName = ''
  const propLines: string[] = []
  const extraProps: CustomProps = {}
  let serial: string | undefined
  let socModel: string | undefined
  let socPlatform: string | undefined
  let vendorFp: string | undefined
  let displayId: string | undefined
  let incremental: string | undefined
  let firstApiLevel: number | undefined
  let dpi: number | undefined
  let androidId: string | undefined
  let aiEnabled = false
  let aiValue = ''

  for (const rawLine of lines) {
    const line = rawLine.trim()
    if (!line || line.startsWith('#')) continue

    const secMatch = line.match(/^\[([^\]]+)\]$/)
    if (secMatch) {
      section = secMatch[1]
      continue
    }

    if (!section) {
      if (line.startsWith('NAME=')) {
        headerName = line.slice('NAME='.length).trim()
      }
      continue
    }

    if (section === 'android_id.conf') {
      if (line === 'ENABLED') {
        aiEnabled = true
      } else if (line.startsWith('VALUE=')) {
        aiValue = resolveDslTokens(line.slice('VALUE='.length).trim()).toLowerCase()
      }
      continue
    }

    if (
      section === 'device_identity.conf' ||
      section === 'build_info.conf' ||
      section === 'identifiers.conf' ||
      section === 'custom.conf'
    ) {
      const firstComma = line.indexOf(',')
      if (firstComma < 0) continue
      const state = line.slice(0, firstComma).trim().toUpperCase()
      if (state !== 'ENABLED') continue
      const rest = line.slice(firstComma + 1)
      const secondComma = rest.indexOf(',')
      if (secondComma < 0) continue
      const propKey = rest.slice(0, secondComma).trim()
      const propVal = resolveDslTokens(rest.slice(secondComma + 1).trim())
      if (!propKey || !propVal) continue

      propLines.push(`${propKey}=${propVal}`)
      if (propKey === 'ro.serialno' || propKey === 'ro.boot.serialno') {
        serial = propVal
      } else if (propKey === 'ro.soc.model') {
        socModel = propVal
      } else if (propKey === 'ro.board.platform') {
        socPlatform = propVal
      } else if (propKey === 'ro.vendor.build.fingerprint') {
        vendorFp = propVal
      } else if (propKey === 'ro.build.display.id') {
        displayId = propVal
      } else if (propKey === 'ro.build.version.incremental') {
        incremental = propVal
      } else if (propKey === 'ro.product.first_api_level') {
        const n = parseInt(propVal, 10)
        if (!Number.isNaN(n) && n > 0) firstApiLevel = n
      } else if (propKey === 'ro.sf.lcd_density') {
        const n = parseInt(propVal, 10)
        if (!Number.isNaN(n) && n >= 120 && n <= 640) dpi = n
      } else if (!KNOWN_TEMPLATE_PROP_KEYS.has(propKey)) {
        extraProps[propKey] = propVal
      }
    }
  }

  if (aiEnabled && isValidSsaid(aiValue)) {
    androidId = aiValue
  }

  if (propLines.length === 0) {
    throw new Error('No enabled properties found in DeviceSpoofLab persona file')
  }

  const converted = convertPropertyTextToTemplate(propLines.join('\n'))
  const tpl: Template = sanitizeTemplate({
    ...converted.template,
    ...(serial ? { serial } : {}),
    ...(socModel ? { soc_model: socModel } : {}),
    ...(socPlatform ? { soc_platform: socPlatform } : {}),
    ...(vendorFp ? { vendor_fingerprint: vendorFp } : {}),
    ...(displayId ? { display_id: displayId } : {}),
    ...(incremental ? { incremental } : {}),
    ...(firstApiLevel ? { first_api_level: firstApiLevel } : {}),
    ...(dpi ? { dpi } : {}),
    ...(androidId ? { android_id: androidId } : {}),
    ...(Object.keys(extraProps).length > 0 ? { custom_props: extraProps } : {}),
    author: 'DeviceSpoofLab Persona',
  })

  return {
    name: headerName || converted.name || fallbackName,
    template: tpl,
  }
}

export function parsePersonaText(text: string, fallbackName: string): ParsedPersonaResult {
  const trimmed = text.trim()
  if (!trimmed) {
    throw new Error('Persona file is empty')
  }

  if (trimmed.startsWith('{')) {
    const parsed = JSON.parse(trimmed) as Template & { name?: string }
    const name = (typeof parsed.name === 'string' && parsed.name.trim()) || fallbackName
    const { name: _omit, ...rest } = parsed
    void _omit
    return {
      name,
      template: sanitizeTemplate(rest),
    }
  }

  const dsl = parseDeviceSpoofLabPersona(text, fallbackName)
  if (dsl) {
    return dsl
  }

  const converted = convertPropertyTextToTemplate(text)
  return {
    name: converted.name || fallbackName,
    template: sanitizeTemplate(converted.template),
  }
}
