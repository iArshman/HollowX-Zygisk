import { ref, computed } from 'vue'

export type Locale = 'en' | 'zh' | 'tr'

const messages: Record<Locale, Record<string, string>> = {
  en: {
    'nav.home': 'Home',
    'nav.apps': 'Apps',
    'nav.profiles': 'Profiles',
    'nav.settings': 'Settings',

    'common.save': 'Save',
    'common.save_apply': 'Save & Apply',
    'common.cancel': 'Cancel',
    'common.reset': 'Reset',
    'common.delete': 'Delete',
    'common.edit': 'Edit',
    'common.close': 'Close',
    'common.clear': 'Clear',
    'common.search': 'Search',
    'common.loading': 'Loading...',
    'common.saved': 'Saved. Restart target app to apply.',

    'config.load_failed': 'Failed to load configuration',
    'config.save_failed': 'Failed to save configuration',
    'config.backup_used': 'Restored configuration from local backup',

    'home.active': 'HollowX Active',
    'home.safe_mode': 'Safe Mode Active',
    'home.safe_mode_desc': 'Boot-Guard reverted SSAID changes after incomplete boots.',
    'home.safe_mode_resume': 'Resume Normal Mode',
    'home.engine_sub': 'Zero-LSPosed Zygisk COW Engine',
    'home.cta_spoof': 'Spoof an App',
    'home.cta_global': 'Configure Global',
    'home.mode_global_and_per_app': 'Global + {count} Per-App Overrides',
    'home.mode_global_only': 'Global Spoofing Active',
    'home.mode_per_app_only': 'Per-App Only · {count} Apps',
    'home.mode_idle': 'Per-App Only · No Apps Configured',

    'home.global_section': 'Global Spoofing',
    'home.global_title': 'Global Device Profile',
    'home.global_off_sub': 'Off — Only explicitly configured apps are spoofed',
    'home.global_on_empty': 'Enabled — Tap to pick a device profile',
    'home.global_protected_note': 'Core system & root managers are auto-protected',

    'home.metrics.apps': 'Per-App',
    'home.metrics.profiles': 'Profiles',
    'home.metrics.safety': 'Audit',
    'home.metrics.clean': 'Clean',

    'home.active_apps_section': 'Active Per-App Overrides',
    'home.view_all_apps': 'Manage all apps',
    'home.no_active_apps': 'No per-app overrides yet. Tap any app in Apps to customize.',

    'home.protection_section': 'Protection',
    'home.boot_guard_title': 'Boot-Guard Auto-Recovery',
    'home.boot_guard_sub': 'Reverts SSAID automatically after 2 failed boots',

    'apps.title': 'Apps',
    'apps.search_placeholder': 'Search apps or packages...',
    'apps.filter.all': 'All',
    'apps.filter.spoofed': 'Spoofed',
    'apps.filter.custom': 'Per-App',
    'apps.filter.excluded': 'Excluded',
    'apps.filter.system': 'System',
    'apps.status.global': 'Global · {device}',
    'apps.status.excluded': 'Excluded from Global',
    'apps.status.off': 'Not spoofed',
    'apps.empty': 'No matching apps found',
    'apps.loading': 'Loading installed apps...',

    'app_sheet.mode_section': 'Spoofing Scope',
    'app_sheet.mode_global': 'Global',
    'app_sheet.mode_custom': 'Custom',
    'app_sheet.mode_exclude': 'Bypass',
    'app_sheet.spoof_toggle': 'Spoof this app',
    'app_sheet.spoof_toggle_sub': 'Override Build & system properties in-process',
    'app_sheet.device_section': 'Device Identity',
    'app_sheet.choose_device': 'Choose Device',
    'app_sheet.randomize': 'Random',
    'app_sheet.no_device': 'No device selected yet',
    'app_sheet.network_section': 'Carrier, SIM & Region',
    'app_sheet.pick_carrier': 'Select Region / Carrier',
    'app_sheet.network_real': 'Using real SIM, carrier & timezone',
    'app_sheet.ssaid_section': 'Android ID (SSAID)',
    'app_sheet.ssaid_sub': 'Unique 16-hex ID per app (ABX-safe, reboot to apply)',
    'app_sheet.ssaid_reboot': 'Reboot required for Android ID change to take effect',
    'app_sheet.advanced_title': 'Advanced Properties',
    'app_sheet.advanced_sub': 'Fingerprint, Build ID, SoC, DPI, Denylist & Custom Props',
    'app_sheet.reset_app': 'Reset App',

    'global_sheet.title': 'Global Device Profile',
    'global_sheet.enable_title': 'Enable Global Spoofing',
    'global_sheet.enable_sub': 'Applies to all apps while per-app overrides take priority',
    'global_sheet.excluded_info': '{count} app(s) manually excluded from Global',

    'profiles.title': 'Profiles',
    'profiles.tab.mine': 'Saved',
    'profiles.tab.curated': 'Curated',
    'profiles.tab.catalog': '54k Catalog',
    'profiles.new': 'New Profile',
    'profiles.import': 'Import Backup',
    'profiles.export': 'Export Backup',
    'profiles.empty': 'No saved profiles yet. Save one from Curated or 54k Catalog.',
    'profiles.apps_using': '{count} app(s)',
    'profiles.set_global': 'Set Global',
    'profiles.save_to_mine': 'Save',
    'profiles.search_catalog': 'Search 54,827 certified Android devices...',

    'settings.title': 'Settings',
    'settings.appearance': 'Appearance',
    'settings.theme': 'Theme',
    'settings.theme.system': 'System',
    'settings.theme.light': 'Light',
    'settings.theme.dark': 'Dark',
    'settings.accent': 'Accent Color',
    'settings.language': 'Language',
    'settings.protection': 'Protection & Safety',
    'settings.safety_audit': 'Prop Safety Auditor',
    'settings.safety_clean': 'All active profiles passed safety checks',
    'settings.safety_issues': '{count} warning(s) found — tap to review',
    'settings.restore_ssaid': 'Restore All Android IDs',
    'settings.restore_ssaid_sub': 'Revert settings_ssaid.xml from original backup',
    'settings.tools': 'Tools',
    'settings.convert_prop': 'Convert build.prop / ROM ZIP',
    'settings.convert_prop_sub': 'Extract a reusable device profile from any ROM file',
    'settings.developer': 'Developer',
    'settings.debug': 'Debug Logging',
    'settings.debug_sub': 'Write logs to /data/adb/hollowx/logs/hollowx.log',
    'settings.denylist': 'Default Force Denylist Unmount',
    'settings.denylist_sub': 'Hide mount traces for all spoofed apps by default',
    'settings.about': 'About',
    'settings.about_sub': 'Zero-LSPosed Zygisk COW Spoofer · GPL-3.0',
  },
  zh: {
    'nav.home': '主页',
    'nav.apps': '应用',
    'nav.profiles': '机型库',
    'nav.settings': '设置',
    'common.save': '保存',
    'common.save_apply': '保存并生效',
    'common.cancel': '取消',
    'common.reset': '重置',
    'common.delete': '删除',
    'common.edit': '编辑',
    'common.close': '关闭',
    'common.clear': '清除',
    'common.search': '搜索',
    'common.loading': '加载中...',
    'common.saved': '已保存，重启目标应用生效。',
    'home.active': 'HollowX 运行中',
    'home.safe_mode': '安全模式已触发',
    'home.safe_mode_desc': 'Boot-Guard 在异常启动后已自动回滚 SSAID。',
    'home.safe_mode_resume': '恢复正常模式',
    'home.engine_sub': '无 LSPosed · Zygisk COW 引擎',
    'home.cta_spoof': '伪装应用',
    'home.cta_global': '配置全局机型',
    'home.global_section': '全局伪装',
    'home.global_title': '全局设备配置',
    'home.global_off_sub': '已关闭 — 仅伪装单独配置的应用',
    'home.global_on_empty': '已开启 — 点击选择全局机型',
    'home.global_protected_note': '系统核心与 Root 管理器已自动排除保护',
    'home.metrics.apps': '独立应用',
    'home.metrics.profiles': '已存机型',
    'home.metrics.safety': '安全检查',
    'home.metrics.clean': '正常',
    'home.active_apps_section': '已配置独立应用',
    'home.view_all_apps': '管理全部应用',
    'home.no_active_apps': '暂无独立应用配置，前往「应用」页点击任意应用即可设置。',
    'home.protection_section': '安全防护',
    'home.boot_guard_title': 'Boot-Guard 启动保护',
    'home.boot_guard_sub': '连续 2 次启动异常自动回滚 SSAID',
    'apps.title': '应用',
    'apps.search_placeholder': '搜索应用名称或包名...',
    'apps.filter.all': '全部',
    'apps.filter.spoofed': '已伪装',
    'apps.filter.custom': '独立配置',
    'apps.filter.excluded': '已排除',
    'apps.filter.system': '系统应用',
    'profiles.title': '机型库',
    'profiles.tab.mine': '我的机型',
    'profiles.tab.curated': '精选',
    'profiles.tab.catalog': '5.4万机型库',
    'settings.title': '设置',
    'settings.appearance': '外观',
    'settings.theme': '主题',
    'settings.theme.system': '跟随系统',
    'settings.theme.light': '浅色',
    'settings.theme.dark': '深色',
    'settings.accent': '强调色',
    'settings.language': '语言',
    'settings.protection': '保护与安全',
    'settings.tools': '工具',
    'settings.developer': '开发者',
    'settings.about': '关于',
  },
  tr: {
    'nav.home': 'Ana Sayfa',
    'nav.apps': 'Uygulamalar',
    'nav.profiles': 'Profiller',
    'nav.settings': 'Ayarlar',
    'common.save': 'Kaydet',
    'common.save_apply': 'Kaydet ve Uygula',
    'common.cancel': 'İptal',
    'common.reset': 'Sıfırla',
    'common.delete': 'Sil',
    'common.edit': 'Düzenle',
    'common.close': 'Kapat',
    'common.clear': 'Temizle',
    'common.saved': 'Kaydedildi. Uygulamayı yeniden başlatın.',
    'home.active': 'HollowX Aktif',
    'apps.title': 'Uygulamalar',
    'profiles.title': 'Profiller',
    'settings.title': 'Ayarlar',
  },
}

const currentLocale = ref<Locale>('en')

function detectSystemLocale(): Locale {
  if (typeof navigator === 'undefined') return 'en'
  const lang = navigator.language.toLowerCase()
  if (lang.startsWith('zh')) return 'zh'
  if (lang.startsWith('tr')) return 'tr'
  return 'en'
}

export function setLocale(lang: 'system' | Locale) {
  currentLocale.value = lang === 'system' ? detectSystemLocale() : lang
}

export function useI18n() {
  const locale = computed(() => currentLocale.value)

  function t(key: string, params?: Record<string, string | number>): string {
    const dict = messages[currentLocale.value]
    let str = dict?.[key] ?? messages.en[key] ?? key
    if (params) {
      for (const [k, v] of Object.entries(params)) {
        str = str.replace(new RegExp(`\{${k}\}`, 'g'), String(v))
      }
    }
    return str
  }

  return { locale, t }
}
