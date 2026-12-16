// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2025-2026 Seyud
// Device Faker: https://github.com/Seyud/device_faker
//
// Offline Device Catalog (54,827 records) & Global Carrier Catalog (1,670 operators)
// Sourced from Guise (https://github.com/Lecheeel/Guise, Apache-2.0, Author & Maintainer: Lecheeel)
// Upstream carriers: mcc-mnc-list.json (MIT, Copyright (c) 2016 Peter Bakondy)

import type { CustomProps, Template } from '../types'

export interface GuiseDeviceEntry {
  brand: string
  marketingName: string
  model: string
  codename: string
}

export interface GuiseOperatorEntry {
  country: string
  plmn: string
  name: string
}

interface RawGuiseDevicesPayload {
  b: string[]
  r: [number, string, string, string][]
}

export interface RegionQuickPreset {
  id: string
  label: string
  country: string
  plmn: string
  carrierName: string
  timezone: string
  locale: string
}

export const COUNTRY_LOCALE_TZ: Record<
  string,
  { timezone: string; locale: string; label: string }
> = {
  us: { timezone: 'America/New_York', locale: 'en-US', label: 'United States' },
  gb: { timezone: 'Europe/London', locale: 'en-GB', label: 'United Kingdom' },
  pk: { timezone: 'Asia/Karachi', locale: 'en-PK', label: 'Pakistan' },
  in: { timezone: 'Asia/Kolkata', locale: 'en-IN', label: 'India' },
  jp: { timezone: 'Asia/Tokyo', locale: 'ja-JP', label: 'Japan' },
  kr: { timezone: 'Asia/Seoul', locale: 'ko-KR', label: 'South Korea' },
  cn: { timezone: 'Asia/Shanghai', locale: 'zh-CN', label: 'China' },
  tw: { timezone: 'Asia/Taipei', locale: 'zh-TW', label: 'Taiwan' },
  hk: { timezone: 'Asia/Hong_Kong', locale: 'zh-HK', label: 'Hong Kong' },
  sg: { timezone: 'Asia/Singapore', locale: 'en-SG', label: 'Singapore' },
  de: { timezone: 'Europe/Berlin', locale: 'de-DE', label: 'Germany' },
  fr: { timezone: 'Europe/Paris', locale: 'fr-FR', label: 'France' },
  ca: { timezone: 'America/Toronto', locale: 'en-CA', label: 'Canada' },
  au: { timezone: 'Australia/Sydney', locale: 'en-AU', label: 'Australia' },
  ae: { timezone: 'Asia/Dubai', locale: 'ar-AE', label: 'United Arab Emirates' },
  sa: { timezone: 'Asia/Riyadh', locale: 'ar-SA', label: 'Saudi Arabia' },
  tr: { timezone: 'Europe/Istanbul', locale: 'tr-TR', label: 'Turkey' },
  br: { timezone: 'America/Sao_Paulo', locale: 'pt-BR', label: 'Brazil' },
  id: { timezone: 'Asia/Jakarta', locale: 'id-ID', label: 'Indonesia' },
  my: { timezone: 'Asia/Kuala_Lumpur', locale: 'ms-MY', label: 'Malaysia' },
  ph: { timezone: 'Asia/Manila', locale: 'en-PH', label: 'Philippines' },
  th: { timezone: 'Asia/Bangkok', locale: 'th-TH', label: 'Thailand' },
  vn: { timezone: 'Asia/Ho_Chi_Minh', locale: 'vi-VN', label: 'Vietnam' },
  nl: { timezone: 'Europe/Amsterdam', locale: 'nl-NL', label: 'Netherlands' },
  es: { timezone: 'Europe/Madrid', locale: 'es-ES', label: 'Spain' },
  it: { timezone: 'Europe/Rome', locale: 'it-IT', label: 'Italy' },
  ru: { timezone: 'Europe/Moscow', locale: 'ru-RU', label: 'Russia' },
  mx: { timezone: 'America/Mexico_City', locale: 'es-MX', label: 'Mexico' },
}

export const REGION_QUICK_PRESETS: RegionQuickPreset[] = [
  {
    id: 'us_tmobile',
    label: 'US · T-Mobile',
    country: 'us',
    plmn: '310260',
    carrierName: 'T-Mobile',
    timezone: 'America/New_York',
    locale: 'en-US',
  },
  {
    id: 'gb_vodafone',
    label: 'UK · Vodafone',
    country: 'gb',
    plmn: '23415',
    carrierName: 'Vodafone UK',
    timezone: 'Europe/London',
    locale: 'en-GB',
  },
  {
    id: 'jp_docomo',
    label: 'JP · NTT Docomo',
    country: 'jp',
    plmn: '44010',
    carrierName: 'NTT DOCOMO',
    timezone: 'Asia/Tokyo',
    locale: 'ja-JP',
  },
  {
    id: 'de_telekom',
    label: 'DE · Telekom',
    country: 'de',
    plmn: '26201',
    carrierName: 'Telekom.de',
    timezone: 'Europe/Berlin',
    locale: 'de-DE',
  },
  {
    id: 'pk_jazz',
    label: 'PK · Jazz',
    country: 'pk',
    plmn: '41001',
    carrierName: 'Jazz',
    timezone: 'Asia/Karachi',
    locale: 'en-PK',
  },
  {
    id: 'sg_singtel',
    label: 'SG · Singtel',
    country: 'sg',
    plmn: '52501',
    carrierName: 'Singtel',
    timezone: 'Asia/Singapore',
    locale: 'en-SG',
  },
  {
    id: 'ae_etisalat',
    label: 'AE · Etisalat',
    country: 'ae',
    plmn: '42402',
    carrierName: 'Etisalat',
    timezone: 'Asia/Dubai',
    locale: 'ar-AE',
  },
  {
    id: 'tr_turkcell',
    label: 'TR · Turkcell',
    country: 'tr',
    plmn: '28601',
    carrierName: 'Turkcell',
    timezone: 'Europe/Istanbul',
    locale: 'tr-TR',
  },
]

let cachedDevices: RawGuiseDevicesPayload | null = null
let cachedOperators: GuiseOperatorEntry[] | null = null

export async function loadGuiseDevicesPayload(): Promise<RawGuiseDevicesPayload> {
  if (cachedDevices) return cachedDevices
  const res = await window.fetch('./data/guise_devices.json')
  if (!res.ok) {
    throw new Error(`Failed to load Guise device catalog (${res.status})`)
  }
  const data = (await res.json()) as RawGuiseDevicesPayload
  cachedDevices = data
  return data
}

export async function loadGuiseOperators(): Promise<GuiseOperatorEntry[]> {
  if (cachedOperators) return cachedOperators
  const res = await window.fetch('./data/guise_operators.json')
  if (!res.ok) {
    throw new Error(`Failed to load Guise carrier catalog (${res.status})`)
  }
  const raw = (await res.json()) as [string, string, string][]
  cachedOperators = raw.map(([country, plmn, name]) => ({ country, plmn, name }))
  return cachedOperators
}

export const POPULAR_PHONE_BRANDS = [
  'Samsung',
  'Google',
  'Xiaomi',
  'OnePlus',
  'OPPO',
  'vivo',
  'ASUS',
  'Nothing',
  'Sony',
  'Motorola',
  'realme',
  'HONOR',
  'ZTE',
  'Lenovo',
  'Huawei',
  'TECNO',
] as const

const POPULAR_BRAND_SET = new Set(POPULAR_PHONE_BRANDS.map((b) => b.toLowerCase()))

function isLikelyNonPhone(name: string, codename: string): boolean {
  const s = `${name} ${codename}`.toLowerCase()
  return (
    s.includes('tv box') ||
    s.includes('tvbox') ||
    s.includes('android tv') ||
    s.includes('google tv') ||
    s.includes('puck') ||
    s.includes('set-top') ||
    s.includes('projector') ||
    s.includes('watch')
  )
}

export function getCatalogBrandChips(payload: RawGuiseDevicesPayload): string[] {
  const available = new Map<string, string>()
  for (const b of payload.b) {
    available.set(b.toLowerCase(), b)
  }
  const picked: string[] = []
  for (const brand of POPULAR_PHONE_BRANDS) {
    const match = available.get(brand.toLowerCase())
    if (match) picked.push(match)
  }
  if (picked.length > 0) return picked
  return payload.b.slice(0, 16)
}

export function searchGuiseDevices(
  payload: RawGuiseDevicesPayload,
  opts: { query?: string; brand?: string; limit?: number }
): { items: GuiseDeviceEntry[]; totalMatches: number } {
  const tokens = (opts.query || '').trim().toLowerCase().split(/\s+/).filter(Boolean)
  const brandFilter = (opts.brand || '').trim().toLowerCase()
  const limit = opts.limit ?? 60
  const items: GuiseDeviceEntry[] = []
  const isDefaultBrowse = tokens.length === 0 && !brandFilter
  let totalMatches = 0

  if (isDefaultBrowse) {
    const prioritized: GuiseDeviceEntry[] = []
    for (let i = payload.r.length - 1; i >= 0; i -= 1) {
      const [bIdx, marketingName, model, codename] = payload.r[i]
      const brand = payload.b[bIdx] || ''
      if (!POPULAR_BRAND_SET.has(brand.toLowerCase())) continue
      if (isLikelyNonPhone(marketingName, codename)) continue
      if (prioritized.length < limit) {
        prioritized.push({ brand, marketingName, model, codename })
      } else {
        break
      }
    }
    return { items: prioritized, totalMatches: payload.r.length }
  }

  for (let i = 0; i < payload.r.length; i += 1) {
    const [bIdx, marketingName, model, codename] = payload.r[i]
    const brand = payload.b[bIdx] || ''
    if (brandFilter && brand.toLowerCase() !== brandFilter) continue
    if (tokens.length > 0) {
      const hay = `${brand} ${marketingName} ${model} ${codename}`.toLowerCase()
      let ok = true
      for (let t = 0; t < tokens.length; t += 1) {
        if (!hay.includes(tokens[t])) {
          ok = false
          break
        }
      }
      if (!ok) continue
    }
    totalMatches += 1
    if (items.length < limit) {
      items.push({ brand, marketingName, model, codename })
    }
  }

  return { items, totalMatches }
}

export function pickRandomGuiseDevice(
  payload: RawGuiseDevicesPayload,
  opts: { query?: string; brand?: string }
): GuiseDeviceEntry | null {
  const { items, totalMatches } = searchGuiseDevices(payload, {
    query: opts.query,
    brand: opts.brand,
    limit: 5000,
  })
  if (totalMatches === 0 || items.length === 0) return null
  return items[Math.floor(Math.random() * items.length)]
}

export function guiseDeviceToTemplateKey(entry: GuiseDeviceEntry): string {
  const raw = `${entry.brand}_${entry.model}_${entry.codename}`
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '_')
    .replace(/^_+|_+$/g, '')
  return raw.slice(0, 48) || 'guise_device'
}

function sanitizePropToken(raw: string, fallback: string): string {
  const clean = raw.replace(/[^a-zA-Z0-9._-]+/g, '').trim()
  return clean || fallback
}

function deterministicBuildNumber(seed: string): string {
  let hash = 2166136261
  for (let i = 0; i < seed.length; i += 1) {
    hash ^= seed.charCodeAt(i)
    hash = Math.imul(hash, 16777619)
  }
  const num = (hash >>> 0) % 90000000
  return String(10000000 + num)
}

function inferCatalogHardware(
  brand: string,
  codename: string
): {
  hardware: string
  board: string
  socModel: string
  socPlatform: string
  dpi: number
} {
  const b = brand.toLowerCase()
  if (b === 'google') {
    return {
      hardware: codename || 'komodo',
      board: codename || 'komodo',
      socModel: 'Tensor G4',
      socPlatform: 'zumapro',
      dpi: 480,
    }
  }
  if (b === 'samsung') {
    return {
      hardware: 'qcom',
      board: 'pineapple',
      socModel: 'SM8650',
      socPlatform: 'pineapple',
      dpi: 450,
    }
  }
  if (b === 'vivo' || b === 'iqoo' || b === 'tecno' || b === 'infinix') {
    return {
      hardware: 'mt6991',
      board: codename || 'mt6991',
      socModel: 'MT6991',
      socPlatform: 'mt6991',
      dpi: 480,
    }
  }
  if (b === 'huawei' || b === 'honor') {
    return {
      hardware: 'qcom',
      board: codename || 'kalama',
      socModel: 'SM8550',
      socPlatform: 'kalama',
      dpi: 440,
    }
  }
  return {
    hardware: 'qcom',
    board: 'pineapple',
    socModel: 'SM8650',
    socPlatform: 'pineapple',
    dpi: 480,
  }
}

export function guiseDeviceToTemplate(entry: GuiseDeviceEntry): Template {
  const brandClean = sanitizePropToken(entry.brand, 'Android')
  const codenameClean = sanitizePropToken(entry.codename || entry.model, 'device')
  const buildId = 'AP3A.250205.002'
  const incremental = deterministicBuildNumber(`${entry.brand}:${entry.model}:${entry.codename}`)
  const fp = `${brandClean}/${codenameClean}/${codenameClean}:15/${buildId}/${incremental}:user/release-keys`
  const hw = inferCatalogHardware(entry.brand, codenameClean)

  return {
    manufacturer: entry.brand,
    brand: entry.brand,
    model: entry.model,
    device: entry.codename || codenameClean,
    name: codenameClean,
    product: codenameClean,
    marketname: entry.marketingName || entry.model,
    hardware: hw.hardware,
    board: hw.board,
    soc_model: hw.socModel,
    soc_platform: hw.socPlatform,
    android_version: '15',
    sdk_int: 35,
    first_api_level: 34,
    security_patch: '2025-11-05',
    dpi: hw.dpi,
    build_id: buildId,
    display_id: buildId,
    incremental,
    fingerprint: fp,
    vendor_fingerprint: fp,
    characteristics: 'nosdcard',
    description: `${entry.brand} ${entry.marketingName || entry.model}`,
    author: 'Play Catalog',
    packages: [],
  }
}

export const CARRIER_REGION_PROP_KEYS = [
  'gsm.sim.operator.numeric',
  'gsm.sim.operator.alpha',
  'gsm.sim.operator.iso-country',
  'gsm.operator.numeric',
  'gsm.operator.alpha',
  'gsm.operator.iso-country',
  'persist.sys.timezone',
  'persist.sys.locale',
  'ro.product.locale',
] as const

export function buildRegionCarrierProps(opts: {
  carrierName?: string
  plmn?: string
  countryIso?: string
  timezone?: string
  locale?: string
}): CustomProps {
  const props: CustomProps = {}
  const plmn = (opts.plmn || '').trim()
  const alpha = (opts.carrierName || '').trim()
  const iso = (opts.countryIso || '').trim().toLowerCase()
  const tz = (opts.timezone || '').trim()
  const loc = (opts.locale || '').trim()

  if (plmn) {
    props['gsm.sim.operator.numeric'] = plmn
    props['gsm.operator.numeric'] = plmn
  }
  if (alpha) {
    props['gsm.sim.operator.alpha'] = alpha
    props['gsm.operator.alpha'] = alpha
  }
  if (iso) {
    props['gsm.sim.operator.iso-country'] = iso
    props['gsm.operator.iso-country'] = iso
  }
  if (tz) {
    props['persist.sys.timezone'] = tz
  }
  if (loc) {
    props['persist.sys.locale'] = loc
    props['ro.product.locale'] = loc
  }
  return props
}
