import type {
  AppConfig,
  Config,
  CustomProps,
  DeviceInfo,
  GlobalConfig,
  NumericSetting,
  Template,
  TemplateMeta,
} from '../types'

type UnknownRecord = Record<string, unknown>

function isRecord(value: unknown): value is UnknownRecord {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function asOptionalString(value: unknown): string | undefined {
  if (typeof value !== 'string') return undefined
  return value.trim().length > 0 ? value : undefined
}

function asOptionalBoolean(value: unknown): boolean | undefined {
  return typeof value === 'boolean' ? value : undefined
}

function asOptionalInteger(value: unknown): number | undefined {
  if (typeof value !== 'number' || !Number.isInteger(value) || value < 0) return undefined
  return value
}

function asOptionalFloat(value: unknown, min: number, max: number): number | undefined {
  if (typeof value !== 'number' || !Number.isFinite(value)) return undefined
  if (value < min || value > max) return undefined
  return value
}

function normalizeSsaidTargets(value: unknown): Record<string, string> | undefined {
  if (!isRecord(value)) return undefined
  const out: Record<string, string> = {}
  for (const [pkg, hex] of Object.entries(value)) {
    if (typeof hex !== 'string') continue
    const cleanPkg = pkg.trim()
    const cleanHex = hex.trim().toLowerCase()
    if (cleanPkg.includes('.') && /^[0-9a-f]{16}$/.test(cleanHex)) {
      out[cleanPkg] = cleanHex
    }
  }
  return Object.keys(out).length > 0 ? out : undefined
}

function asOptionalNumericSetting(value: unknown): NumericSetting | undefined {
  if (value === '__DELETE__') return value
  return asOptionalInteger(value)
}

function normalizeStringList(value: unknown): string[] | undefined {
  if (!Array.isArray(value)) return undefined
  const items = Array.from(
    new Set(
      value
        .filter((item): item is string => typeof item === 'string')
        .map((item) => item.trim())
        .filter((item) => item.length > 0)
    )
  )
  return items.length > 0 ? items : undefined
}

function normalizePackages(value: unknown): string[] | undefined {
  return normalizeStringList(value)
}

function normalizeCustomProps(value: unknown): CustomProps | undefined {
  if (!isRecord(value)) return undefined
  const customProps: CustomProps = {}
  for (const [key, entryValue] of Object.entries(value)) {
    if (typeof entryValue !== 'string' || key.trim().length === 0) continue
    customProps[key] = entryValue
  }
  return Object.keys(customProps).length > 0 ? customProps : undefined
}

export function normalizeDeviceInfoFields(source: UnknownRecord): Partial<DeviceInfo> {
  const normalized: Partial<DeviceInfo> = {}
  const strKeys = [
    'manufacturer',
    'brand',
    'model',
    'device',
    'product',
    'hardware',
    'board',
    'soc_model',
    'soc_platform',
    'name',
    'marketname',
    'fingerprint',
    'vendor_fingerprint',
    'build_id',
    'display_id',
    'incremental',
    'security_patch',
    'serial',
    'characteristics',
    'android_version',
    'drm_security_level',
    'locale',
    'timezone',
    'spoof_installer',
    'gpu_vendor',
    'gpu_renderer',
    'android_id',
    'vulkan_vendor_id',
    'vulkan_device_id',
    'gl_version',
    'boot_id',
    'wifi_mac',
  ] as const

  for (const key of strKeys) {
    const val = asOptionalString(source[key])
    if (val !== undefined) normalized[key] = val
  }

  const sdkInt = asOptionalNumericSetting(source.sdk_int)
  if (sdkInt !== undefined) normalized.sdk_int = sdkInt
  const firstApi = asOptionalInteger(source.first_api_level)
  if (firstApi !== undefined && firstApi > 0) normalized.first_api_level = firstApi

  const dpi = asOptionalInteger(source.dpi)
  if (dpi !== undefined && dpi >= 120 && dpi <= 640) normalized.dpi = dpi

  const ramGb = asOptionalInteger(source.ram_gb)
  if (ramGb !== undefined && ramGb > 0 && ramGb <= 128) normalized.ram_gb = ramGb

  const storageGb = asOptionalInteger(source.storage_gb)
  if (storageGb !== undefined && storageGb > 0 && storageGb <= 8192) {
    normalized.storage_gb = storageGb
  }

  const batteryMah = asOptionalInteger(source.battery_mah)
  if (batteryMah !== undefined && batteryMah >= 500 && batteryMah <= 30000) {
    normalized.battery_mah = batteryMah
  }

  const uptimeSecs = asOptionalInteger(source.uptime_secs)
  if (uptimeSecs !== undefined) normalized.uptime_secs = uptimeSecs

  const locLat = asOptionalFloat(source.location_lat, -90, 90)
  if (locLat !== undefined) normalized.location_lat = locLat

  const locLon = asOptionalFloat(source.location_lon, -180, 180)
  if (locLon !== undefined) normalized.location_lon = locLon

  const customProps = normalizeCustomProps(source.custom_props)
  if (customProps !== undefined) normalized.custom_props = customProps

  const forceDenylistUnmount = asOptionalBoolean(source.force_denylist_unmount)
  if (forceDenylistUnmount !== undefined) {
    normalized.force_denylist_unmount = forceDenylistUnmount
  }

  const companionResetprop = asOptionalBoolean(source.companion_resetprop)
  if (companionResetprop !== undefined) {
    normalized.companion_resetprop = companionResetprop
  }
  const hideVpn = asOptionalBoolean(source.hide_vpn)
  if (hideVpn !== undefined) {
    normalized.hide_vpn = hideVpn
  }
  const hideAdb = asOptionalBoolean(source.hide_adb)
  if (hideAdb !== undefined) {
    normalized.hide_adb = hideAdb
  }
  const browserSpoof = asOptionalBoolean(source.browser_spoof)
  if (browserSpoof !== undefined) {
    normalized.browser_spoof = browserSpoof
  }
  const hideMaps = normalizeStringList(source.hide_maps)
  if (hideMaps !== undefined) {
    normalized.hide_maps = hideMaps
  }

  return normalized
}

export function extractTemplateMeta(input: unknown): TemplateMeta | undefined {
  const source = isRecord(input) ? input : {}
  const meta: TemplateMeta = {}
  const version = asOptionalString(source.version)
  if (version !== undefined) meta.version = version
  const versionCode = asOptionalInteger(source.version_code)
  if (versionCode !== undefined) meta.version_code = versionCode
  const author = asOptionalString(source.author)
  if (author !== undefined) meta.author = author
  const description = asOptionalString(source.description)
  if (description !== undefined) meta.description = description
  return Object.keys(meta).length > 0 ? meta : undefined
}

export function sanitizeTemplate(input: unknown): Template {
  const source = isRecord(input) ? input : {}
  const normalized: Template = { ...normalizeDeviceInfoFields(source) }
  const packages = normalizePackages(source.packages)
  if (packages !== undefined) normalized.packages = packages
  const ssaidTargets = normalizeSsaidTargets(source.ssaid_targets ?? source.ssaidTargets)
  if (ssaidTargets !== undefined) normalized.ssaid_targets = ssaidTargets
  const meta = extractTemplateMeta(source)
  if (meta !== undefined) Object.assign(normalized, meta)
  return normalized
}

export function sanitizeAppConfig(input: unknown): AppConfig | null {
  const source = isRecord(input) ? input : {}
  const packageName = asOptionalString(source.package)
  if (!packageName) return null
  return {
    package: packageName,
    ...normalizeDeviceInfoFields(source),
  }
}

export function sanitizeGlobalConfig(input: unknown): GlobalConfig | undefined {
  if (!isRecord(input)) return undefined
  const deviceFields = normalizeDeviceInfoFields(input)
  const template = asOptionalString(input.template)
  const excludePackages = normalizePackages(input.exclude_packages)
  const enabled = Boolean(input.enabled)

  const hasContent =
    enabled ||
    template !== undefined ||
    (excludePackages && excludePackages.length > 0) ||
    Object.keys(deviceFields).length > 0

  if (!hasContent) return undefined

  const result: GlobalConfig = {
    enabled,
    ...deviceFields,
  }
  if (template !== undefined) result.template = template
  if (excludePackages !== undefined) result.exclude_packages = excludePackages
  return result
}

export function mergeTemplateWithExisting(
  incoming: Template,
  existing?: Template | null
): Template {
  const sanitized = sanitizeTemplate(incoming)
  if (!existing) return sanitized
  const merged: Template = { ...sanitized }
  if (merged.packages === undefined && existing.packages && existing.packages.length > 0) {
    merged.packages = [...existing.packages]
  }
  return merged
}

export function mergeAppConfigWithExisting(
  incoming: AppConfig,
  _existing?: AppConfig | null
): AppConfig {
  return sanitizeAppConfig(incoming) || { package: incoming.package }
}

export function sanitizeConfigForSave(input: Config): Config {
  const sanitized: Config = {}
  if (typeof input.default_force_denylist_unmount === 'boolean') {
    sanitized.default_force_denylist_unmount = input.default_force_denylist_unmount
  }
  const defaultHideMaps = normalizeStringList(input.default_hide_maps)
  if (defaultHideMaps !== undefined) {
    sanitized.default_hide_maps = defaultHideMaps
  }
  if (typeof input.debug === 'boolean') {
    sanitized.debug = input.debug
  }
  if (typeof input.stealth_boot_state === 'boolean') {
    sanitized.stealth_boot_state = input.stealth_boot_state
  }
  if (typeof input.stealth_selinux === 'boolean') {
    sanitized.stealth_selinux = input.stealth_selinux
  }
  if (typeof input.stealth_adb_usb === 'boolean') {
    sanitized.stealth_adb_usb = input.stealth_adb_usb
  }
  if (typeof input.stealth_anti_emulator === 'boolean') {
    sanitized.stealth_anti_emulator = input.stealth_anti_emulator
  }

  const globalCfg = sanitizeGlobalConfig(input.global)
  if (globalCfg) {
    sanitized.global = globalCfg
  }

  if (isRecord(input.templates)) {
    const templates: Record<string, Template> = {}
    for (const [name, tpl] of Object.entries(input.templates)) {
      if (name.trim().length === 0) continue
      templates[name] = sanitizeTemplate(tpl)
    }
    if (Object.keys(templates).length > 0) {
      sanitized.templates = templates
    }
  }

  if (Array.isArray(input.apps)) {
    const apps: AppConfig[] = []
    for (const item of input.apps) {
      const app = sanitizeAppConfig(item)
      if (app) apps.push(app)
    }
    if (apps.length > 0) {
      sanitized.apps = apps
    }
  }

  return sanitized
}
