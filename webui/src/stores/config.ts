import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import type { Config, Template, AppConfig, GlobalConfig } from '../types'
import {
  readFile,
  writeFile,
  checkFileExistsStrictly,
  mkdir,
  getModuleInfo,
  getModuleDir,
  execCommand,
} from '../utils/ksu'
import { parse as parseToml, stringify as stringifyToml } from 'smol-toml'
import {
  mergeAppConfigWithExisting,
  mergeTemplateWithExisting,
  sanitizeConfigForSave,
  sanitizeGlobalConfig,
} from '../utils/config'
import {
  configWriteKey,
  filterOutOwnConfigKeys,
  ownConfigKeys,
  resolveAppConfig,
  resolvePackageConfig,
  resolveTemplateConfig,
} from '../utils/package'
import { showToast } from '../utils/toast'
import { useI18n } from '../utils/i18n'

const CONFIG_PATH = '/data/adb/hollowx/config/config.toml'
const CONFIG_DIR = '/data/adb/hollowx/config'

const MODULE_PROP_FALLBACK_PATHS = [
  '/data/adb/modules/hollowx/module.prop',
  '/data/adb/modules_update/hollowx/module.prop',
]

const CONFIG_BACKUP_KEY = 'hollowx_config_backup_v2'

function parseModulePropValue(content: string, key: string): string {
  const match = content.match(new RegExp(`^${key}=(.+)$`, 'm'))
  return match ? match[1].trim() : ''
}

export const useConfigStore = defineStore('config', () => {
  const config = ref<Config>({})
  const moduleVersion = ref('v2.0.3')
  const moduleAuthor = ref('Arshman')
  const loading = ref(false)
  const error = ref<string | null>(null)
  const bootstrapping = ref(false)
  const configReady = ref(false)
  const moduleMetaReady = ref(false)
  const templateOrder = ref<string[]>([])
  const { t } = useI18n()
  let bootstrapPromise: Promise<void> | null = null

  function saveConfigBackup(content: string) {
    if (typeof localStorage === 'undefined') return
    localStorage.setItem(CONFIG_BACKUP_KEY, content)
  }

  function loadConfigBackup(): string | null {
    if (typeof localStorage === 'undefined') return null
    return localStorage.getItem(CONFIG_BACKUP_KEY)
  }

  function rebuildTemplateOrder() {
    templateOrder.value = Object.keys(config.value.templates || {})
  }

  async function loadConfig() {
    loading.value = true
    error.value = null
    try {
      let content: string | null = null
      try {
        content = await readFile(CONFIG_PATH)
      } catch {
        content = null
      }

      if (content && content.trim().length > 0) {
        config.value = parseToml(content) as Config
        rebuildTemplateOrder()
        saveConfigBackup(content)
        return
      }

      const fileStatus = await checkFileExistsStrictly(CONFIG_PATH)
      const backup = loadConfigBackup()
      if (fileStatus === 'missing' && !backup) {
        await mkdir(CONFIG_DIR)
        config.value = {}
        rebuildTemplateOrder()
        await saveConfig()
        return
      }
      throw new Error(t('config.load_failed'))
    } catch (e) {
      error.value = e instanceof Error ? e.message : String(e)
      const backup = loadConfigBackup()
      if (backup) {
        try {
          config.value = parseToml(backup) as Config
          rebuildTemplateOrder()
          error.value = null
          showToast(t('config.backup_used'))
          return
        } catch {
          // fallthrough
        }
      }
      if (import.meta.env?.DEV) {
        config.value = {
          debug: false,
          default_force_denylist_unmount: false,
          global: {
            enabled: true,
            manufacturer: 'Google',
            brand: 'google',
            marketname: 'Pixel 9 Pro XL',
            model: 'Pixel 9 Pro XL',
            device: 'komodo',
            product: 'komodo',
            fingerprint: 'google/komodo/komodo:15/AP4A.250205.002/12821495:user/release-keys',
            build_id: 'AP4A.250205.002',
            android_version: '15',
            sdk_int: 35,
            soc_model: 'Tensor G4',
            exclude_packages: ['com.android.settings'],
            custom_props: {
              'gsm.sim.operator.alpha': 'T-Mobile',
              'gsm.sim.operator.numeric': '310260',
              'gsm.sim.operator.iso-country': 'us',
              'persist.sys.timezone': 'America/New_York',
              'persist.sys.locale': 'en-US',
            },
          },
          templates: {
            rog_phone_9_pro: {
              manufacturer: 'asus',
              brand: 'asus',
              marketname: 'ROG Phone 9 Pro',
              model: 'ASUS_AI2501',
              device: 'AI2501',
              product: 'WW_AI2501',
              fingerprint:
                'asus/WW_AI2501/AI2501:15/AQ3A.240812.002/35.1810.1810.228:user/release-keys',
              android_version: '15',
              sdk_int: 35,
              soc_model: 'SM8750',
              packages: ['com.tencent.tmgp.sgame'],
            },
            galaxy_s25_ultra: {
              manufacturer: 'samsung',
              brand: 'samsung',
              marketname: 'Galaxy S25 Ultra',
              model: 'SM-S938B',
              device: 'pa3q',
              product: 'pa3qxxx',
              android_version: '15',
              sdk_int: 35,
              soc_model: 'SM8750',
              packages: [],
            },
          },
          apps: [
            {
              package: 'com.zhiliaoapp.musically',
              manufacturer: 'samsung',
              brand: 'samsung',
              marketname: 'Galaxy S25 Ultra',
              model: 'SM-S938B',
              device: 'pa3q',
              custom_props: {
                'gsm.sim.operator.alpha': 'NTT DOCOMO',
                'gsm.sim.operator.numeric': '44010',
                'gsm.sim.operator.iso-country': 'jp',
                'persist.sys.timezone': 'Asia/Tokyo',
                'persist.sys.locale': 'ja-JP',
              },
            },
          ],
        }
        rebuildTemplateOrder()
        error.value = null
      }
    } finally {
      loading.value = false
    }
  }

  async function saveConfig() {
    loading.value = true
    error.value = null
    try {
      const configToSave = sanitizeConfigForSave(config.value)
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      const content = stringifyToml(configToSave as any)
      await mkdir(CONFIG_DIR)
      await writeFile(CONFIG_PATH, content)
      config.value = configToSave
      rebuildTemplateOrder()
      saveConfigBackup(content)
    } catch (e) {
      error.value = e instanceof Error ? e.message : String(e)
      showToast(t('config.save_failed'), 'error')
      throw e
    } finally {
      loading.value = false
    }
  }

  async function loadModuleInfo() {
    const info = await getModuleInfo()
    const paths = info?.moduleDir
      ? [`${info.moduleDir.replace(/\/+$/, '')}/module.prop`, ...MODULE_PROP_FALLBACK_PATHS]
      : MODULE_PROP_FALLBACK_PATHS

    for (const path of paths) {
      try {
        const content = await readFile(path)
        const version = parseModulePropValue(content, 'version')
        const author = parseModulePropValue(content, 'author')
        if (version) moduleVersion.value = version
        if (author) moduleAuthor.value = author
        if (version || author) return
      } catch {
        // try next fallback path
      }
    }
  }

  async function bootstrap(force = false) {
    if (!force && configReady.value && moduleMetaReady.value) return
    if (bootstrapPromise) return bootstrapPromise

    bootstrapping.value = true
    bootstrapPromise = (async () => {
      try {
        const [configResult, metaResult] = await Promise.allSettled([
          loadConfig(),
          loadModuleInfo(),
        ])
        if (configResult.status === 'fulfilled') configReady.value = true
        if (metaResult.status === 'fulfilled') moduleMetaReady.value = true
      } finally {
        bootstrapping.value = false
        bootstrapPromise = null
      }
    })()

    return bootstrapPromise
  }

  // --- Global Profile helpers ---
  const globalConfig = computed<GlobalConfig>(() => ({
    enabled: false,
    ...(config.value.global || {}),
  }))

  const isGlobalEnabled = computed(() => Boolean(config.value.global?.enabled))

  const globalExcludedPackages = computed<string[]>(
    () => config.value.global?.exclude_packages || []
  )

  function isPackageExcludedFromGlobal(pkg: string): boolean {
    const bare = pkg.split('@')[0]
    return globalExcludedPackages.value.some((p) => p === pkg || p === bare)
  }

  function getGlobalDeviceSummary(): string {
    const g = config.value.global
    if (!g) return ''
    if (g.template && config.value.templates?.[g.template]) {
      const tpl = config.value.templates[g.template]
      return g.marketname || g.model || tpl.marketname || tpl.model || g.template
    }
    return g.marketname || g.model || (g.brand && g.device ? `${g.brand} ${g.device}` : '')
  }

  async function setGlobalConfig(next: GlobalConfig) {
    const sanitized = sanitizeGlobalConfig(next)
    config.value.global = sanitized
    await saveConfig()
  }

  async function setGlobalEnabled(enabled: boolean) {
    const current: GlobalConfig = {
      ...(config.value.global || { enabled: false }),
      enabled,
    }
    config.value.global = current
    await saveConfig()
  }

  async function setGlobalFromTemplate(templateName: string) {
    const tpl = config.value.templates?.[templateName]
    if (!tpl) return
    const {
      packages: _p,
      ssaid_targets: _st,
      version: _v,
      version_code: _vc,
      author: _a,
      description: _d,
      ...fields
    } = tpl
    config.value.global = {
      ...fields,
      enabled: true,
      template: templateName,
      exclude_packages: config.value.global?.exclude_packages || [],
    }
    await saveConfig()
  }

  async function setPackageGlobalExclusion(pkg: string, excluded: boolean) {
    const list = new Set(config.value.global?.exclude_packages || [])
    if (excluded) {
      list.add(pkg)
    } else {
      for (const key of ownConfigKeys(pkg)) {
        list.delete(key)
      }
    }
    config.value.global = {
      ...(config.value.global || { enabled: false }),
      exclude_packages: Array.from(list),
    }
    await saveConfig()
  }

  // --- Templates ---
  function getTemplates(): Record<string, Template> {
    return config.value.templates || {}
  }

  function getTemplate(name: string): Template | undefined {
    return config.value.templates?.[name]
  }

  async function setTemplate(name: string, template: Template) {
    if (!config.value.templates) config.value.templates = {}
    config.value.templates[name] = mergeTemplateWithExisting(template, config.value.templates[name])
    rebuildTemplateOrder()
    await saveConfig()
  }

  async function renameTemplate(oldName: string, newName: string, template: Template) {
    if (!config.value.templates) config.value.templates = {}
    const existing = config.value.templates[oldName]
    const merged = mergeTemplateWithExisting(template, existing)
    if (oldName !== newName) {
      delete config.value.templates[oldName]
      if (config.value.global?.template === oldName) {
        config.value.global.template = newName
      }
    }
    config.value.templates[newName] = merged
    rebuildTemplateOrder()
    await saveConfig()
  }

  async function deleteTemplate(name: string) {
    if (!config.value.templates) return
    delete config.value.templates[name]
    if (config.value.global?.template === name) {
      delete config.value.global.template
    }
    rebuildTemplateOrder()
    await saveConfig()
  }

  function getTemplateEntries() {
    return Object.entries(config.value.templates || {}).map(([name, template]) => ({
      name,
      template,
    }))
  }

  // --- Per-App ---
  function getApps(): AppConfig[] {
    return config.value.apps || []
  }

  function getAppConfig(packageName: string): AppConfig | undefined {
    const resolved = resolveAppConfig(packageName, config.value.apps || [])
    return resolved?.app
  }

  function getAppTemplate(packageName: string): string | null {
    const resolved = resolveTemplateConfig(packageName, getTemplateEntries())
    return resolved?.templateName ?? null
  }

  function getEffectiveDeviceForApp(packageName: string): {
    mode: 'custom' | 'template' | 'global' | 'excluded' | 'off'
    label: string
    carrier?: string
    country?: string
    templateName?: string
  } {
    const resolved = resolvePackageConfig(
      packageName,
      config.value.apps || [],
      getTemplateEntries()
    )
    if (resolved?.kind === 'app') {
      const direct = resolved.app
      const label =
        direct.marketname ||
        direct.model ||
        (direct.brand && direct.device ? `${direct.brand} ${direct.device}` : 'Custom Device')
      return {
        mode: 'custom',
        label,
        carrier: direct.custom_props?.['gsm.sim.operator.alpha'],
        country: direct.custom_props?.['gsm.sim.operator.iso-country']?.toUpperCase(),
      }
    }

    if (resolved?.kind === 'template') {
      const tpl = resolved.template
      const label = tpl.marketname || tpl.model || resolved.templateName
      return {
        mode: 'template',
        label,
        templateName: resolved.templateName,
        carrier: tpl.custom_props?.['gsm.sim.operator.alpha'],
        country: tpl.custom_props?.['gsm.sim.operator.iso-country']?.toUpperCase(),
      }
    }

    if (isGlobalEnabled.value) {
      if (isPackageExcludedFromGlobal(packageName)) {
        return { mode: 'excluded', label: '' }
      }
      const g = config.value.global
      return {
        mode: 'global',
        label: getGlobalDeviceSummary() || 'Global Profile',
        carrier: g?.custom_props?.['gsm.sim.operator.alpha'],
        country: g?.custom_props?.['gsm.sim.operator.iso-country']?.toUpperCase(),
      }
    }

    return { mode: 'off', label: '' }
  }

  async function setAppConfig(appConfig: AppConfig) {
    if (!config.value.apps) config.value.apps = []
    const ownKeys = new Set(ownConfigKeys(appConfig.package))
    const existingOwn = config.value.apps.find((a) => ownKeys.has(a.package))
    const writeKey = configWriteKey(appConfig.package, existingOwn?.package)

    // Remove this instance's own keys from template packages (never touching user 0 from a clone)
    if (config.value.templates) {
      for (const tpl of Object.values(config.value.templates)) {
        if (tpl.packages) {
          tpl.packages = filterOutOwnConfigKeys(tpl.packages, appConfig.package)
        }
      }
    }
    // Also un-exclude this instance's own keys from global
    if (config.value.global?.exclude_packages) {
      config.value.global.exclude_packages = filterOutOwnConfigKeys(
        config.value.global.exclude_packages,
        appConfig.package
      )
    }

    const merged = mergeAppConfigWithExisting(
      { ...appConfig, package: writeKey },
      existingOwn || null
    )
    const remaining = config.value.apps.filter((a) => !ownKeys.has(a.package))
    remaining.push(merged)
    config.value.apps = remaining
    await saveConfig()
  }

  async function assignAppToTemplate(packageName: string, templateName: string) {
    if (!config.value.templates?.[templateName]) return
    const ownKeys = new Set(ownConfigKeys(packageName))
    const writeKey = configWriteKey(packageName)

    if (config.value.apps) {
      config.value.apps = config.value.apps.filter((a) => !ownKeys.has(a.package))
    }
    for (const [name, tpl] of Object.entries(config.value.templates)) {
      const cleaned = tpl.packages ? filterOutOwnConfigKeys(tpl.packages, packageName) : []
      if (name === templateName) {
        const set = new Set(cleaned)
        set.add(writeKey)
        tpl.packages = Array.from(set)
      } else if (tpl.packages) {
        tpl.packages = cleaned
      }
    }
    if (config.value.global?.exclude_packages) {
      config.value.global.exclude_packages = filterOutOwnConfigKeys(
        config.value.global.exclude_packages,
        packageName
      )
    }
    await saveConfig()
  }

  async function setTemplatePackages(templateName: string, packages: string[]) {
    if (!config.value.templates?.[templateName]) return
    const cleanSet = new Set(packages.filter(Boolean))
    if (config.value.apps) {
      config.value.apps = config.value.apps.filter((a) => !cleanSet.has(a.package))
    }
    for (const [name, tpl] of Object.entries(config.value.templates)) {
      if (name === templateName) {
        tpl.packages = Array.from(cleanSet)
      } else if (tpl.packages) {
        tpl.packages = tpl.packages.filter((p) => !cleanSet.has(p))
      }
    }
    if (config.value.global?.exclude_packages) {
      config.value.global.exclude_packages = config.value.global.exclude_packages.filter(
        (p) => !cleanSet.has(p)
      )
    }
    await saveConfig()
  }

  async function clearAppConfig(packageName: string) {
    const ownKeys = new Set(ownConfigKeys(packageName))
    if (config.value.apps) {
      config.value.apps = config.value.apps.filter((a) => !ownKeys.has(a.package))
    }
    if (config.value.templates) {
      for (const tpl of Object.values(config.value.templates)) {
        if (tpl.packages) {
          tpl.packages = filterOutOwnConfigKeys(tpl.packages, packageName)
        }
      }
    }
    await saveConfig()
  }

  async function setDebug(enabled: boolean) {
    config.value.debug = enabled
    await saveConfig()
  }

  async function setDefaultForceDenylistUnmount(enabled: boolean) {
    config.value.default_force_denylist_unmount = enabled
    await saveConfig()
  }

  async function setStealthFlag(
    flag: 'stealth_boot_state' | 'stealth_selinux' | 'stealth_adb_usb' | 'stealth_anti_emulator',
    enabled: boolean
  ) {
    config.value[flag] = enabled
    await saveConfig()
    if (!import.meta.env?.DEV) {
      try {
        const script = `${getModuleDir()}/common/stealth.sh`.replace(/'/g, "'\\''")
        await execCommand(`sh '${script}' apply`)
      } catch {
        // Applies cleanly on next reboot if live resetprop is unavailable
      }
    }
  }

  async function replaceConfig(nextConfig: Config) {
    config.value = sanitizeConfigForSave(nextConfig)
    rebuildTemplateOrder()
    await saveConfig()
  }

  async function resetToDefaultConfig() {
    config.value = {
      default_force_denylist_unmount: false,
      debug: false,
      stealth_boot_state: false,
      stealth_selinux: false,
      stealth_adb_usb: false,
      stealth_anti_emulator: false,
      global: {
        enabled: false,
        exclude_packages: [],
      },
      templates: {
        pixel_9_pro_xl: {
          manufacturer: 'Google',
          brand: 'google',
          marketname: 'Pixel 9 Pro XL',
          model: 'Pixel 9 Pro XL',
          name: 'komodo',
          device: 'komodo',
          product: 'komodo',
          hardware: 'komodo',
          board: 'komodo',
          fingerprint: 'google/komodo/komodo:15/AP4A.250205.002/12821495:user/release-keys',
          vendor_fingerprint: 'google/komodo/komodo:15/AP4A.250205.002/12821495:user/release-keys',
          build_id: 'AP4A.250205.002',
          incremental: '12821495',
          security_patch: '2025-11-05',
          android_version: '15',
          sdk_int: 35,
          first_api_level: 35,
          dpi: 480,
          soc_model: 'Tensor G4',
          soc_platform: 'zumapro',
          packages: [],
        },
      },
      apps: [],
    }
    await saveConfig()
  }

  // --- Computed Metrics ---
  const templateCount = computed(() => Object.keys(config.value.templates || {}).length)

  const configuredPackages = computed<string[]>(() => {
    const pkgs = new Set<string>()
    for (const app of config.value.apps || []) {
      if (app.package) pkgs.add(app.package)
    }
    for (const tpl of Object.values(config.value.templates || {})) {
      for (const pkg of tpl.packages || []) {
        if (pkg) pkgs.add(pkg)
      }
    }
    return Array.from(pkgs)
  })

  const configuredAppCount = computed(() => configuredPackages.value.length)

  function isPackageConfigured(packageName: string): boolean {
    return Boolean(getAppConfig(packageName)) || Boolean(getAppTemplate(packageName))
  }

  return {
    config,
    moduleVersion,
    moduleAuthor,
    loading,
    error,
    bootstrapping,
    configReady,
    moduleMetaReady,
    templateOrder,
    globalConfig,
    isGlobalEnabled,
    globalExcludedPackages,
    isPackageExcludedFromGlobal,
    getGlobalDeviceSummary,
    setGlobalConfig,
    setGlobalEnabled,
    setGlobalFromTemplate,
    setPackageGlobalExclusion,
    templateCount,
    configuredPackages,
    configuredAppCount,
    loadConfig,
    saveConfig,
    loadModuleInfo,
    bootstrap,
    getTemplates,
    getTemplate,
    setTemplate,
    renameTemplate,
    deleteTemplate,
    getApps,
    getAppConfig,
    getAppTemplate,
    getEffectiveDeviceForApp,
    setAppConfig,
    assignAppToTemplate,
    setTemplatePackages,
    clearAppConfig,
    setDebug,
    setDefaultForceDenylistUnmount,
    setStealthFlag,
    replaceConfig,
    resetToDefaultConfig,
    isPackageConfigured,
  }
})
