// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2025-2026 Seyud
// Device Faker: https://github.com/Seyud/device_faker

import type { AccentSeed } from '../types'

export const DARK_THEME_COLOR = '#111318'
export const LIGHT_THEME_COLOR = '#f8f9fc'

export const ACCENT_SEEDS: { id: AccentSeed; swatch: string; label: string }[] = [
  { id: 'cobalt', swatch: '#2563eb', label: 'Cobalt' },
  { id: 'emerald', swatch: '#0d9488', label: 'Teal' },
  { id: 'violet', swatch: '#6d28d9', label: 'Indigo' },
  { id: 'amber', swatch: '#b45309', label: 'Amber' },
  { id: 'crimson', swatch: '#be123c', label: 'Rose' },
]

export function applyThemeToDocument(dark: boolean, seed: AccentSeed = 'cobalt') {
  const root = document.documentElement
  const background = dark ? DARK_THEME_COLOR : LIGHT_THEME_COLOR

  root.classList.toggle('dark', dark)
  root.dataset.theme = dark ? 'dark' : 'light'
  root.dataset.seed = seed
  root.style.colorScheme = dark ? 'dark' : 'light'
  root.style.backgroundColor = background

  if (document.body) {
    document.body.style.backgroundColor = background
  }

  const app = document.getElementById('app')
  if (app) {
    app.style.backgroundColor = background
  }

  const meta = document.getElementById('theme-color')
  if (meta) {
    meta.setAttribute('content', background)
  }
}
