export type CustomProps = Record<string, string>

export type NumericSetting = number | '__DELETE__'

export type AccentSeed = 'cobalt' | 'emerald' | 'violet' | 'amber' | 'crimson'

export interface DeviceInfo {
  manufacturer?: string
  brand?: string
  model?: string
  device?: string
  product?: string
  hardware?: string
  board?: string
  soc_model?: string
  name?: string
  marketname?: string
  fingerprint?: string
  build_id?: string
  display_id?: string
  incremental?: string
  security_patch?: string
  characteristics?: string
  android_version?: string
  sdk_int?: NumericSetting
  dpi?: number
  custom_props?: CustomProps
  force_denylist_unmount?: boolean
  companion_resetprop?: boolean
}

export interface GlobalConfig extends DeviceInfo {
  enabled: boolean
  template?: string
  exclude_packages?: string[]
}

export interface Template extends DeviceInfo {
  packages?: string[]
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
  debug?: boolean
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
}
