import type { AccentSeed, ContrastLevel, FontKey, MotionScheme, ShapeScale } from '../types'
import { applySchemeToRoot, isValidHexColor, schemeFromSeed } from './m3eColor'

export interface AccentSeedOption {
  id: Exclude<AccentSeed, 'custom'>
  label: string
  seed: string
  swatch: string
  keepChroma?: boolean
}

export const ACCENT_SEEDS: AccentSeedOption[] = [
  { id: 'emerald', label: 'Teal', seed: '#00696E', swatch: '#5ED6DC' },
  { id: 'cobalt', label: 'Blue', seed: '#0B57D0', swatch: '#8AB4F8' },
  { id: 'violet', label: 'Purple', seed: '#6750A4', swatch: '#CFBCFF' },
  { id: 'green', label: 'Green', seed: '#2E6A45', swatch: '#7EDB9F' },
  { id: 'amber', label: 'Amber', seed: '#8B5000', swatch: '#FDB87C' },
  { id: 'crimson', label: 'Coral', seed: '#984061', swatch: '#FFB1C8' },
  { id: 'mono', label: 'Mono', seed: '#4A4459', swatch: '#B8B2C4', keepChroma: true },
]

export interface FontOption {
  key: FontKey
  label: string
  preview: string
  displayFamily: string
  bodyFamily: string
  google?: string
}

export const FONT_OPTIONS: FontOption[] = [
  {
    key: 'robotoFlex',
    label: 'Roboto Flex',
    preview: 'Expressive variable sans',
    displayFamily:
      "'Roboto Flex', 'Google Sans Flex', 'Google Sans', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
    bodyFamily:
      "'Roboto Flex', 'Google Sans Text', 'Google Sans', Roboto, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
    google: 'Roboto+Flex:opsz,wght@8..144,400..800',
  },
  {
    key: 'roboto',
    label: 'Roboto',
    preview: 'Classic crisp geometric',
    displayFamily: "Roboto, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
    bodyFamily: "Roboto, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
    google: 'Roboto:wght@400;500;600;700',
  },
  {
    key: 'robotoSerif',
    label: 'Roboto Serif',
    preview: 'Editorial warm serif',
    displayFamily: "'Roboto Serif', Georgia, 'Times New Roman', serif",
    bodyFamily: "'Roboto Serif', Georgia, 'Times New Roman', serif",
    google: 'Roboto+Serif:opsz,wght@8..144,400..700',
  },
  {
    key: 'system',
    label: 'System',
    preview: 'Native device font',
    displayFamily: "system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
    bodyFamily: "system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
  },
]

export interface M3EAppearanceConfig {
  theme: 'system' | 'light' | 'dark'
  accentSeed: AccentSeed
  customSeedHex?: string
  contrast: ContrastLevel
  shapeScale: ShapeScale
  fontKey: FontKey
  emphasizedType: boolean
  motionScheme: MotionScheme
}

const loadedFonts = new Set<string>()

/** Non-blocking Google Fonts progressive enhancement (gracefully falls back offline). */
export function ensureFontLoaded(fontKey: FontKey) {
  if (typeof document === 'undefined') return
  const opt = FONT_OPTIONS.find((f) => f.key === fontKey)
  if (!opt?.google || loadedFonts.has(opt.google)) return
  loadedFonts.add(opt.google)
  const link = document.createElement('link')
  link.rel = 'stylesheet'
  link.href = `https://fonts.googleapis.com/css2?family=${opt.google}&display=swap`
  link.onerror = () => {
    loadedFonts.delete(opt.google!)
    link.remove()
  }
  document.head.appendChild(link)
}

export function resolveSeedMeta(
  seed: AccentSeed,
  customHex?: string
): { hex: string; keepChroma: boolean } {
  if (seed === 'custom' && customHex && isValidHexColor(customHex)) {
    return { hex: customHex.trim().toUpperCase(), keepChroma: false }
  }
  const found = ACCENT_SEEDS.find((s) => s.id === seed) ?? ACCENT_SEEDS[0]
  return { hex: found.seed, keepChroma: Boolean(found.keepChroma) }
}

export function resolveIsDark(theme: 'system' | 'light' | 'dark'): boolean {
  const prefersDark =
    typeof window !== 'undefined' &&
    Boolean(window.matchMedia?.('(prefers-color-scheme: dark)').matches)
  return theme === 'dark' || (theme === 'system' && prefersDark)
}

export function applyM3EAppearance(cfg: M3EAppearanceConfig) {
  if (typeof document === 'undefined') return
  const root = document.documentElement
  const isDark = resolveIsDark(cfg.theme)

  root.classList.toggle('dark', isDark)
  root.setAttribute('data-theme', isDark ? 'dark' : 'light')
  root.setAttribute('data-seed', cfg.accentSeed || 'emerald')
  root.setAttribute('data-contrast', cfg.contrast || 'standard')
  root.setAttribute('data-shape', cfg.shapeScale || 'rounded')
  root.setAttribute('data-motion', cfg.motionScheme || 'expressive')
  root.setAttribute('data-type-emph', cfg.emphasizedType ? 'on' : 'off')

  // 1. Dynamic tonal color scheme (CIE L*a*b* / LCH)
  const { hex, keepChroma } = resolveSeedMeta(cfg.accentSeed, cfg.customSeedHex)
  const scheme = schemeFromSeed(hex, {
    dark: isDark,
    contrast: cfg.contrast || 'standard',
    keepChroma,
  })
  applySchemeToRoot(root, scheme)

  // Keep Android browser / WebView status-bar theme-color synchronized
  const metaTheme = document.querySelector('meta[name="theme-color"]')
  if (metaTheme) {
    metaTheme.setAttribute('content', scheme.surface)
  }

  // 2. Font family axis
  const fontOpt = FONT_OPTIONS.find((f) => f.key === cfg.fontKey) ?? FONT_OPTIONS[0]
  root.style.setProperty('--font-display', fontOpt.displayFamily)
  root.style.setProperty('--font-sans', fontOpt.bodyFamily)
  ensureFontLoaded(fontOpt.key)
}
