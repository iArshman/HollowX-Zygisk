import type { AccentSeed } from '../types'

export interface AccentSeedOption {
  id: AccentSeed
  label: string
  swatch: string
}

export const ACCENT_SEEDS: AccentSeedOption[] = [
  { id: 'cobalt', label: 'Cobalt', swatch: '#1a73e8' },
  { id: 'emerald', label: 'Teal', swatch: '#00897b' },
  { id: 'violet', label: 'Indigo', swatch: '#5e35b1' },
  { id: 'amber', label: 'Amber', swatch: '#c76d00' },
  { id: 'crimson', label: 'Rose', swatch: '#c2185b' },
]

export function applyAccentSeed(seed: AccentSeed) {
  document.documentElement.setAttribute('data-seed', seed || 'cobalt')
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
