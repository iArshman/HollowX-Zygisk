import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { AccentSeed, Settings, SurfaceStyle } from '../types'
import { setLocale } from '../utils/i18n'
import { applyAppearance, normalizeAccentSeed } from '../utils/theme'

const SETTINGS_KEY = 'hollowx_settings_v4'

const DEFAULT_SETTINGS: Settings = {
  theme: 'dark',
  language: 'system',
  showSystemApps: false,
  accentSeed: 'teal',
  surfaceStyle: 'glass',
}

export const useSettingsStore = defineStore('settings', () => {
  const settings = ref<Settings>({ ...DEFAULT_SETTINGS })

  const theme = ref<Settings['theme']>(DEFAULT_SETTINGS.theme)
  const language = ref<Settings['language']>(DEFAULT_SETTINGS.language)
  const showSystemApps = ref(DEFAULT_SETTINGS.showSystemApps)
  const accentSeed = ref<AccentSeed>(DEFAULT_SETTINGS.accentSeed)
  const surfaceStyle = ref<SurfaceStyle>(DEFAULT_SETTINGS.surfaceStyle)

  let mediaListenerBound = false

  function syncAppearance() {
    applyAppearance({
      theme: theme.value,
      accentSeed: accentSeed.value,
      surfaceStyle: surfaceStyle.value,
    })
  }

  function bindSystemThemeListener() {
    if (mediaListenerBound || typeof window === 'undefined' || !window.matchMedia) return
    mediaListenerBound = true
    const mq = window.matchMedia('(prefers-color-scheme: dark)')
    const onChange = () => {
      if (theme.value === 'system') syncAppearance()
    }
    if (typeof mq.addEventListener === 'function') {
      mq.addEventListener('change', onChange)
    }
  }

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
        settings.value = { ...DEFAULT_SETTINGS, ...parsed }
      }
    } catch {
      // ignore
    }

    theme.value = settings.value.theme || 'dark'
    language.value = settings.value.language || 'system'
    showSystemApps.value = Boolean(settings.value.showSystemApps)
    accentSeed.value = normalizeAccentSeed(settings.value.accentSeed)
    surfaceStyle.value = settings.value.surfaceStyle === 'solid' ? 'solid' : 'glass'

    bindSystemThemeListener()
    syncAppearance()
    setLocale(language.value)
  }

  function setTheme(next: Settings['theme']) {
    settings.value.theme = next
    theme.value = next
    syncAppearance()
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
    const clean = normalizeAccentSeed(seed)
    settings.value.accentSeed = clean
    accentSeed.value = clean
    syncAppearance()
    saveSettings()
  }

  function setSurfaceStyle(next: SurfaceStyle) {
    settings.value.surfaceStyle = next
    surfaceStyle.value = next
    syncAppearance()
    saveSettings()
  }

  return {
    settings,
    theme,
    language,
    showSystemApps,
    accentSeed,
    surfaceStyle,
    loadSettings,
    setTheme,
    setLanguage,
    setShowSystemApps,
    setAccentSeed,
    setSurfaceStyle,
  }
})
