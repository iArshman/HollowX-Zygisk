import { defineStore } from 'pinia'
import { ref } from 'vue'
import type {
  AccentSeed,
  ContrastLevel,
  FontKey,
  MotionScheme,
  Settings,
  ShapeScale,
} from '../types'
import { setLocale } from '../utils/i18n'
import { applyM3EAppearance } from '../utils/theme'
import { isValidHexColor } from '../utils/m3eColor'

const SETTINGS_KEY = 'hollowx_settings_v3'

const DEFAULT_SETTINGS: Settings = {
  theme: 'dark',
  language: 'system',
  showSystemApps: false,
  accentSeed: 'emerald',
  customSeedHex: '#6750A4',
  contrast: 'standard',
  shapeScale: 'rounded',
  fontKey: 'robotoFlex',
  emphasizedType: true,
  motionScheme: 'expressive',
}

export const useSettingsStore = defineStore('settings', () => {
  const settings = ref<Settings>({ ...DEFAULT_SETTINGS })

  const theme = ref<Settings['theme']>(DEFAULT_SETTINGS.theme)
  const language = ref<Settings['language']>(DEFAULT_SETTINGS.language)
  const showSystemApps = ref(DEFAULT_SETTINGS.showSystemApps)
  const accentSeed = ref<AccentSeed>(DEFAULT_SETTINGS.accentSeed)
  const customSeedHex = ref<string>(DEFAULT_SETTINGS.customSeedHex)
  const contrast = ref<ContrastLevel>(DEFAULT_SETTINGS.contrast)
  const shapeScale = ref<ShapeScale>(DEFAULT_SETTINGS.shapeScale)
  const fontKey = ref<FontKey>(DEFAULT_SETTINGS.fontKey)
  const emphasizedType = ref<boolean>(DEFAULT_SETTINGS.emphasizedType)
  const motionScheme = ref<MotionScheme>(DEFAULT_SETTINGS.motionScheme)

  let mediaListenerBound = false

  function syncAppearance() {
    applyM3EAppearance({
      theme: theme.value,
      accentSeed: accentSeed.value,
      customSeedHex: customSeedHex.value,
      contrast: contrast.value,
      shapeScale: shapeScale.value,
      fontKey: fontKey.value,
      emphasizedType: emphasizedType.value,
      motionScheme: motionScheme.value,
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
    accentSeed.value = settings.value.accentSeed || 'emerald'
    customSeedHex.value = isValidHexColor(settings.value.customSeedHex || '')
      ? settings.value.customSeedHex.toUpperCase()
      : DEFAULT_SETTINGS.customSeedHex
    contrast.value = settings.value.contrast || 'standard'
    shapeScale.value = settings.value.shapeScale || 'rounded'
    fontKey.value = settings.value.fontKey || 'robotoFlex'
    emphasizedType.value =
      typeof settings.value.emphasizedType === 'boolean' ? settings.value.emphasizedType : true
    motionScheme.value = settings.value.motionScheme || 'expressive'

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
    settings.value.accentSeed = seed
    accentSeed.value = seed
    syncAppearance()
    saveSettings()
  }

  function setCustomSeedHex(hex: string) {
    const clean = hex.trim().toUpperCase()
    if (!isValidHexColor(clean)) return
    settings.value.customSeedHex = clean
    customSeedHex.value = clean
    settings.value.accentSeed = 'custom'
    accentSeed.value = 'custom'
    syncAppearance()
    saveSettings()
  }

  function setContrast(next: ContrastLevel) {
    settings.value.contrast = next
    contrast.value = next
    syncAppearance()
    saveSettings()
  }

  function setShapeScale(next: ShapeScale) {
    settings.value.shapeScale = next
    shapeScale.value = next
    syncAppearance()
    saveSettings()
  }

  function setFontKey(next: FontKey) {
    settings.value.fontKey = next
    fontKey.value = next
    syncAppearance()
    saveSettings()
  }

  function setEmphasizedType(next: boolean) {
    settings.value.emphasizedType = next
    emphasizedType.value = next
    syncAppearance()
    saveSettings()
  }

  function setMotionScheme(next: MotionScheme) {
    settings.value.motionScheme = next
    motionScheme.value = next
    syncAppearance()
    saveSettings()
  }

  return {
    settings,
    theme,
    language,
    showSystemApps,
    accentSeed,
    customSeedHex,
    contrast,
    shapeScale,
    fontKey,
    emphasizedType,
    motionScheme,
    loadSettings,
    setTheme,
    setLanguage,
    setShowSystemApps,
    setAccentSeed,
    setCustomSeedHex,
    setContrast,
    setShapeScale,
    setFontKey,
    setEmphasizedType,
    setMotionScheme,
  }
})
