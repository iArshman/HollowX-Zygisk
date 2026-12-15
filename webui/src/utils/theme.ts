import type { AccentSeed } from '../types'

export interface AccentSeedOption {
  id: AccentSeed
  label: string
  swatch: string
}

export const ACCENT_SEEDS: AccentSeedOption[] = [
  { id: 'emerald', label: 'Cyan', swatch: '#85D2E0' },
  { id: 'cobalt', label: 'Cobalt', swatch: '#8AB4F8' },
  { id: 'violet', label: 'Indigo', swatch: '#CFBCFF' },
  { id: 'amber', label: 'Copper', swatch: '#FDB87C' },
  { id: 'crimson', label: 'Rose', swatch: '#FFB1C8' },
]

export function applyAccentSeed(seed: AccentSeed) {
  document.documentElement.setAttribute('data-seed', seed || 'emerald')
}

export function applyTheme(theme: 'system' | 'light' | 'dark') {
  const root = document.documentElement
  const prefersDark =
    typeof window !== 'undefined' &&
    window.matchMedia &&
    window.matchMedia('(prefers-color-scheme: dark)').matches

  const isDark = theme === 'dark' || (theme === 'system' && prefersDark)
  root.classList.toggle('dark', isDark)
  root.setAttribute('data-theme', isDark ? 'dark' : 'light')
}
