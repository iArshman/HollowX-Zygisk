export type CustomProps = Record<string, string>
export type NumericSetting = number | '__DELETE__'
export type AccentSeed =
  'emerald' | 'cobalt' | 'violet' | 'green' | 'amber' | 'crimson' | 'mono' | 'custom'
export type ContrastLevel = 'standard' | 'medium' | 'high'
export type ShapeScale = 'square' | 'rounded' | 'full'
export type FontKey = 'robotoFlex' | 'roboto' | 'robotoSerif' | 'system'
export type MotionScheme = 'expressive' | 'standard'
export type DrmLevel = 'L1' | 'L3'

export interface DeviceInfo {
  manufacturer?: string
  brand?: string
  model?: string
  device?: string
  product?: string
  hardware?: string
  board?: string
  soc_model?: string
  soc_platform?: string
  name?: string
  marketname?: string
  fingerprint?: string
  vendor_fingerprint?: string
  build_id?: string
  display_id?: string
  incremental?: string
  security_patch?: string
  serial?: string
  characteristics?: string
  android_version?: string
  sdk_int?: NumericSetting
  first_api_level?: number
  drm_security_level?: DrmLevel | string
  dpi?: number
  locale?: string
  timezone?: string
  hide_vpn?: boolean
  hide_adb?: boolean
  spoof_installer?: string
  browser_spoof?: boolean
  gpu_vendor?: string
  gpu_renderer?: string
  android_id?: string
  ram_gb?: number
  storage_gb?: number
  battery_mah?: number
  vulkan_vendor_id?: string
  vulkan_device_id?: string
  gl_version?: string
  boot_id?: string
  uptime_secs?: number
  wifi_mac?: string
  location_lat?: number
  location_lon?: number
  custom_props?: CustomProps
  force_denylist_unmount?: boolean
  companion_resetprop?: boolean
  hide_maps?: string[]
}

export interface GlobalConfig extends DeviceInfo {
  enabled: boolean
  template?: string
  exclude_packages?: string[]
}

export interface Template extends DeviceInfo {
  packages?: string[]
  ssaid_targets?: Record<string, string>
  version?: string
  version_code?: number
  author?: string
  description?: string
}

export interface AppConfig extends DeviceInfo {
  package: string
}

export interface TemplateMeta {
  version?: string
  version_code?: number
  author?: string
  description?: string
}

export interface Config {
  default_force_denylist_unmount?: boolean
  default_hide_maps?: string[]
  debug?: boolean
  stealth_boot_state?: boolean
  stealth_selinux?: boolean
  stealth_adb_usb?: boolean
  stealth_anti_emulator?: boolean
  global?: GlobalConfig
  templates?: Record<string, Template>
  apps?: AppConfig[]
}

export interface InstalledApp {
  packageName: string
  appName: string
  icon?: string
  versionName?: string
  versionCode?: number
  installed?: boolean
  isSystem?: boolean
}

export interface Settings {
  theme: 'system' | 'light' | 'dark'
  language: 'system' | 'en' | 'zh' | 'tr'
  showSystemApps: boolean
  accentSeed: AccentSeed
  customSeedHex: string
  contrast: ContrastLevel
  shapeScale: ShapeScale
  fontKey: FontKey
  emphasizedType: boolean
  motionScheme: MotionScheme
}
