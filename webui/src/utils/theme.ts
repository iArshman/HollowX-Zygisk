import type { AccentSeed, SurfaceStyle } from '../types'
import { applySchemeToRoot, schemeFromSeed } from './m3eColor'

export interface AccentSeedOption {
  id: AccentSeed
  label: string
  seed: string
  swatch: string
  keepChroma?: boolean
}

export const ACCENT_SEEDS: AccentSeedOption[] = [
  { id: 'teal', label: 'Teal', seed: '#00696E', swatch: '#5ED6DC' },
  { id: 'green', label: 'Green', seed: '#2E6A45', swatch: '#7EDB9F' },
  { id: 'mono', label: 'Mono', seed: '#545B62', swatch: '#B9C0C7', keepChroma: true },
  { id: 'blue', label: 'Blue', seed: '#0B57D0', swatch: '#8AB4F8' },
]

export interface AppearanceConfig {
  theme: 'system' | 'light' | 'dark'
  accentSeed: AccentSeed
  surfaceStyle: SurfaceStyle
}

let robotoFlexLoaded = false

/** Progressive non-blocking load for Roboto Flex (falls back cleanly offline). */
export function ensureRobotoFlexLoaded() {
  if (typeof document === 'undefined' || robotoFlexLoaded) return
  robotoFlexLoaded = true
  const link = document.createElement('link')
  link.rel = 'stylesheet'
  link.href =
    'https://fonts.googleapis.com/css2?family=Roboto+Flex:opsz,wght@8..144,400..700&display=swap'
  link.onerror = () => {
    robotoFlexLoaded = false
    link.remove()
  }
  document.head.appendChild(link)
}

export function normalizeAccentSeed(raw: unknown): AccentSeed {
  if (raw === 'teal' || raw === 'green' || raw === 'mono' || raw === 'blue') return raw
  if (raw === 'emerald') return 'teal'
  if (raw === 'cobalt') return 'blue'
  return 'teal'
}

export function resolveSeedMeta(seed: AccentSeed): { hex: string; keepChroma: boolean } {
  const found = ACCENT_SEEDS.find((s) => s.id === seed) ?? ACCENT_SEEDS[0]
  return { hex: found.seed, keepChroma: Boolean(found.keepChroma) }
}

export function resolveIsDark(theme: 'system' | 'light' | 'dark'): boolean {
  const prefersDark =
    typeof window !== 'undefined' &&
    Boolean(window.matchMedia?.('(prefers-color-scheme: dark)').matches)
  return theme === 'dark' || (theme === 'system' && prefersDark)
}

export function applyAppearance(cfg: AppearanceConfig) {
  if (typeof document === 'undefined') return
  const root = document.documentElement
  const isDark = resolveIsDark(cfg.theme)
  const seed = normalizeAccentSeed(cfg.accentSeed)
  const surface: SurfaceStyle = cfg.surfaceStyle === 'solid' ? 'solid' : 'glass'

  root.classList.toggle('dark', isDark)
  root.setAttribute('data-theme', isDark ? 'dark' : 'light')
  root.setAttribute('data-seed', seed)
  root.setAttribute('data-surface', surface)

  const { hex, keepChroma } = resolveSeedMeta(seed)
  const scheme = schemeFromSeed(hex, {
    dark: isDark,
    contrast: 'standard',
    keepChroma,
  })
  applySchemeToRoot(root, scheme)

  const metaTheme = document.querySelector('meta[name="theme-color"]')
  if (metaTheme) {
    metaTheme.setAttribute('content', scheme.surface)
  }

  ensureRobotoFlexLoaded()
}
