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
  const moduleVersion = ref('v2.0.4')
  const moduleAuthor = ref('Arshman')
  const loading = ref(false)
  const error = ref<string | null>(null)
  const configHealthError = ref<string | null>(null)
  const bootstrapping = ref(false)
  const configReady = ref(false)
  const moduleMetaReady = ref(false)
  const templateOrder = ref<string[]>([])
  const { t } = useI18n()
  let bootstrapPromise: Promise<void> | null = null
  let corruptConfigNeedsBackup = false

  function saveConfigBackup(content: string) {
    if (typeof localStorage === 'undefined') return
    localStorage.setItem(CONFIG_BACKUP_KEY, content)
  }

  function cloneConfig(source: Config): Config {
    return JSON.parse(JSON.stringify(source)) as Config
  }

  async function logConfigErrorToFile(message: string) {
    if (import.meta.env.DEV) return
    const safeMsg = message.replace(/[\r\n]+/g, ' ').replace(/'/g, "'\\''")
    try {
      await execCommand(
        `mkdir -p '/data/adb/hollowx/logs' && printf '[%s] [ERROR] [HollowX] [webui] %s\\n' "$(date '+%Y-%m-%d %H:%M:%S' 2>/dev/null || echo webui)" '${safeMsg}' >> '/data/adb/hollowx/logs/hollowx.log'`
      )
    } catch {
      // Non-fatal if log file is not writable
    }
  }

  async function syncStealthProps(): Promise<boolean> {
    if (import.meta.env.DEV) return true
    try {
      const script = `${getModuleDir()}/common/stealth.sh`.replace(/'/g, "'\\''")
      await execCommand(`sh '${script}' apply`)
      return true
    } catch {
      return false
    }
  }

  function rebuildTemplateOrder() {
    templateOrder.value = Object.keys(config.value.templates || {})
  }

  async function loadConfig() {
    loading.value = true
    error.value = null
    configHealthError.value = null
    try {
      if (import.meta.env.DEV) {
        const { mockDevConfig } = await import('../utils/mockData')
        config.value = cloneConfig(mockDevConfig as Config)
        rebuildTemplateOrder()
        return
      }

      let content: string | null = null
      try {
        content = await readFile(CONFIG_PATH)
      } catch {
        content = null
      }

      if (content && content.trim().length > 0) {
        try {
          config.value = parseToml(content) as Config
          corruptConfigNeedsBackup = false
          rebuildTemplateOrder()
          saveConfigBackup(content)
          return
        } catch (parseErr) {
          const detail = parseErr instanceof Error ? parseErr.message : String(parseErr)
          const msg = `Invalid config.toml syntax (${detail}). Falling back to safe empty defaults.`
          corruptConfigNeedsBackup = true
          config.value = {}
          rebuildTemplateOrder()
          error.value = msg
          configHealthError.value = msg
          showToast('Invalid config.toml — using safe defaults', 'error')
          await logConfigErrorToFile(msg)
          return
        }
      }

      const fileStatus = await checkFileExistsStrictly(CONFIG_PATH)
      const msg =
        fileStatus === 'missing'
          ? `Config file missing at ${CONFIG_PATH}. Falling back to safe empty defaults.`
          : fileStatus === 'exists'
            ? `Config file at ${CONFIG_PATH} is empty. Falling back to safe empty defaults.`
            : `${t('config.load_failed')}. Falling back to safe empty defaults.`
      config.value = {}
      rebuildTemplateOrder()
      error.value = msg
      configHealthError.value = msg
      showToast(
        fileStatus === 'missing'
          ? 'config.toml is missing — using safe defaults'
          : 'config.toml is empty or unreadable — using safe defaults',
        'error'
      )
      await logConfigErrorToFile(msg)
    } catch (e) {
      const detail = e instanceof Error ? e.message : String(e)
      config.value = {}
      rebuildTemplateOrder()
      error.value = detail
      configHealthError.value = `Failed to load ${CONFIG_PATH}: ${detail}`
      showToast(t('config.load_failed'), 'error')
      await logConfigErrorToFile(configHealthError.value)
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
      if (corruptConfigNeedsBackup && !import.meta.env.DEV) {
        const backupPath = `${CONFIG_PATH}.corrupt.${Date.now()}`
        const qSrc = `'${CONFIG_PATH.replace(/'/g, "'\''")}'`
        const qDst = `'${backupPath.replace(/'/g, "'\''")}'`
        await execCommand(`cp -f ${qSrc} ${qDst}`)
        corruptConfigNeedsBackup = false
        showToast(`Backed up invalid config to ${backupPath}`, 'default')
      }
      await writeFile(CONFIG_PATH, content)
      config.value = configToSave
      configHealthError.value = null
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

  async function mutateAndSave(mutator: () => void) {
    const snapshot = cloneConfig(config.value)
    try {
      mutator()
      await saveConfig()
    } catch (e) {
      config.value = snapshot
      rebuildTemplateOrder()
      throw e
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
    await mutateAndSave(() => {
      config.value.global = sanitized
    })
  }

  async function setGlobalEnabled(enabled: boolean) {
    await mutateAndSave(() => {
      const current: GlobalConfig = {
        ...(config.value.global || { enabled: false }),
        enabled,
      }
      config.value.global = current
    })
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
    await mutateAndSave(() => {
      config.value.global = {
        ...fields,
        enabled: true,
        template: templateName,
        exclude_packages: config.value.global?.exclude_packages || [],
      }
    })
  }

  async function setPackageGlobalExclusion(pkg: string, excluded: boolean) {
    await mutateAndSave(() => {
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
    })
  }

  // --- Templates ---
  function getTemplates(): Record<string, Template> {
    return config.value.templates || {}
  }

  function getTemplate(name: string): Template | undefined {
    return config.value.templates?.[name]
  }

  async function setTemplate(name: string, template: Template) {
    await mutateAndSave(() => {
      if (!config.value.templates) config.value.templates = {}
      config.value.templates[name] = mergeTemplateWithExisting(
        template,
        config.value.templates[name]
      )
      rebuildTemplateOrder()
    })
  }

  async function renameTemplate(oldName: string, newName: string, template: Template) {
    await mutateAndSave(() => {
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
    })
  }

  async function deleteTemplate(name: string) {
    if (!config.value.templates) return
    await mutateAndSave(() => {
      if (!config.value.templates) return
      delete config.value.templates[name]
      if (config.value.global?.template === name) {
        delete config.value.global.template
      }
      rebuildTemplateOrder()
    })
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
    await mutateAndSave(() => {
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
    })
  }

  async function assignAppToTemplate(packageName: string, templateName: string) {
    if (!config.value.templates?.[templateName]) return
    await mutateAndSave(() => {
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
    })
  }

  async function setTemplatePackages(templateName: string, packages: string[]) {
    if (!config.value.templates?.[templateName]) return
    await mutateAndSave(() => {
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
    })
  }

  async function clearAppConfig(packageName: string) {
    await mutateAndSave(() => {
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
    })
  }

  async function setDebug(enabled: boolean) {
    await mutateAndSave(() => {
      config.value.debug = enabled
    })
  }

  async function setDefaultForceDenylistUnmount(enabled: boolean) {
    await mutateAndSave(() => {
      config.value.default_force_denylist_unmount = enabled
    })
  }

  async function setStealthFlag(
    flag: 'stealth_boot_state' | 'stealth_selinux' | 'stealth_adb_usb' | 'stealth_anti_emulator',
    enabled: boolean
  ): Promise<{ liveSynced: boolean }> {
    await mutateAndSave(() => {
      config.value[flag] = enabled
    })
    const liveSynced = await syncStealthProps()
    return { liveSynced }
  }

  async function replaceConfig(nextConfig: Config): Promise<{ liveSynced: boolean }> {
    await mutateAndSave(() => {
      config.value = sanitizeConfigForSave(nextConfig)
      rebuildTemplateOrder()
    })
    const liveSynced = await syncStealthProps()
    return { liveSynced }
  }

  async function resetToDefaultConfig(): Promise<{ liveSynced: boolean }> {
    await mutateAndSave(() => {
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
            vendor_fingerprint:
              'google/komodo/komodo:15/AP4A.250205.002/12821495:user/release-keys',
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
    })
    const liveSynced = await syncStealthProps()
    return { liveSynced }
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

  function hasOwnPackageOverride(packageName: string): boolean {
    const resolved = resolvePackageConfig(
      packageName,
      config.value.apps || [],
      getTemplateEntries()
    )
    return Boolean(resolved && !resolved.inherited)
  }

  function isPackageOverrideInherited(packageName: string): boolean {
    const resolved = resolvePackageConfig(
      packageName,
      config.value.apps || [],
      getTemplateEntries()
    )
    return Boolean(resolved && resolved.inherited)
  }

  return {
    config,
    moduleVersion,
    moduleAuthor,
    loading,
    error,
    configHealthError,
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
    hasOwnPackageOverride,
    isPackageOverrideInherited,
  }
})
