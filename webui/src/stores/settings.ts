import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { AccentSeed, Settings } from '../types'
import { setLocale } from '../utils/i18n'
import { applyAccentSeed, applyTheme } from '../utils/theme'

const SETTINGS_KEY = 'hollowx_settings_v3'

export const useSettingsStore = defineStore('settings', () => {
  const settings = ref<Settings>({
    theme: 'dark',
    language: 'system',
    showSystemApps: false,
    accentSeed: 'emerald',
  })

  const theme = ref<Settings['theme']>('dark')
  const language = ref<Settings['language']>('system')
  const showSystemApps = ref(false)
  const accentSeed = ref<AccentSeed>('emerald')

  function saveSettings() {
    try {
      localStorage.setItem(SETTINGS_KEY, JSON.stringify(settings.value))
    } catch {
      // ignore storage errors
    }
  }

  function loadSettings() {
    try {
      const raw = localStorage.getItem(SETTINGS_KEY)
      if (raw) {
        const parsed = JSON.parse(raw) as Partial<Settings>
        settings.value = { ...settings.value, ...parsed }
      }
    } catch {
      // ignore
    }

    theme.value = settings.value.theme
    language.value = settings.value.language
    showSystemApps.value = settings.value.showSystemApps
    accentSeed.value = settings.value.accentSeed || 'emerald'

    applyTheme(theme.value)
    applyAccentSeed(accentSeed.value)
    setLocale(language.value)
  }

  function setTheme(next: Settings['theme']) {
    settings.value.theme = next
    theme.value = next
    applyTheme(next)
    saveSettings()
  }

  function setLanguage(next: Settings['language']) {
    settings.value.language = next
    language.value = next
    setLocale(next)
    saveSettings()
  }

  function setShowSystemApps(enabled: boolean) {
    settings.value.showSystemApps = enabled
    showSystemApps.value = enabled
    saveSettings()
  }

  function setAccentSeed(seed: AccentSeed) {
    settings.value.accentSeed = seed
    accentSeed.value = seed
    applyAccentSeed(seed)
    saveSettings()
  }

  return {
    settings,
    theme,
    language,
    showSystemApps,
    accentSeed,
    loadSettings,
    setTheme,
    setLanguage,
    setShowSystemApps,
    setAccentSeed,
  }
})
