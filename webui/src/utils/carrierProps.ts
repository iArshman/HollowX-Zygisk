import type { CustomProps } from '../types'
import { buildRegionCarrierProps } from './guiseCatalogs'

export const CARRIER_PROP_KEYS = [
  'gsm.sim.operator.alpha',
  'gsm.sim.operator.numeric',
  'gsm.sim.operator.iso-country',
  'gsm.operator.alpha',
  'gsm.operator.numeric',
  'gsm.operator.iso-country',
  'persist.sys.timezone',
  'persist.sys.locale',
  'ro.product.locale',
] as const

export interface CarrierState {
  carrierName: string
  plmn: string
  country: string
  timezone: string
  locale: string
}

export function extractCarrierState(customProps?: CustomProps): CarrierState {
  const p = customProps || {}
  return {
    carrierName: p['gsm.sim.operator.alpha'] || p['gsm.operator.alpha'] || '',
    plmn: p['gsm.sim.operator.numeric'] || p['gsm.operator.numeric'] || '',
    country: (
      p['gsm.sim.operator.iso-country'] ||
      p['gsm.operator.iso-country'] ||
      ''
    ).toLowerCase(),
    timezone: p['persist.sys.timezone'] || '',
    locale: p['persist.sys.locale'] || p['ro.product.locale'] || '',
  }
}

export function hasCarrierState(c: CarrierState): boolean {
  return Boolean(c.carrierName || c.plmn || c.country || c.timezone || c.locale)
}

export function extractNonCarrierPropsText(customProps?: CustomProps): string {
  if (!customProps) return ''
  const carrierSet = new Set<string>(CARRIER_PROP_KEYS)
  return Object.entries(customProps)
    .filter(([k]) => !carrierSet.has(k))
    .map(([k, v]) => `${k}=${v}`)
    .join('\n')
}

export function mergeCarrierAndRawProps(
  carrier: CarrierState,
  rawLines: string
): CustomProps | undefined {
  const merged: CustomProps = {}

  for (const line of rawLines.split('\n')) {
    const trimmed = line.trim()
    if (!trimmed || trimmed.startsWith('#')) continue
    const eq = trimmed.indexOf('=')
    if (eq <= 0) continue
    const key = trimmed.slice(0, eq).trim()
    const val = trimmed.slice(eq + 1).trim()
    if (key) merged[key] = val
  }

  if (hasCarrierState(carrier)) {
    const carrierProps = buildRegionCarrierProps({
      carrierName: carrier.carrierName,
      plmn: carrier.plmn,
      countryIso: carrier.country,
      timezone: carrier.timezone,
      locale: carrier.locale,
    })
    Object.assign(merged, carrierProps)
  }

  return Object.keys(merged).length > 0 ? merged : undefined
}
