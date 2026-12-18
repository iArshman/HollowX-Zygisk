import { ref, computed } from 'vue'

export type Locale = 'en' | 'zh' | 'tr'

const messages: Record<Locale, Record<string, string>> = {
  en: {
    'config.load_failed': 'Failed to load configuration',
    'config.save_failed': 'Failed to save configuration',
    'config.backup_used': 'Restored configuration from local backup',
  },
  zh: {
    'config.load_failed': '加载配置失败',
    'config.save_failed': '保存配置失败',
    'config.backup_used': '已从本地备份恢复配置',
  },
  tr: {
    'config.load_failed': 'Yapılandırma yüklenemedi',
    'config.save_failed': 'Yapılandırma kaydedilemedi',
    'config.backup_used': 'Yapılandırma yerel yedekten geri yüklendi',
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
