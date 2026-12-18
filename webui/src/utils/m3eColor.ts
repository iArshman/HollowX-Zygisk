/* Material 3 Expressive dynamic tonal color engine (CIE L*a*b* / LCH) */

export type ContrastLevel = 'standard' | 'medium' | 'high'

export interface M3EScheme {
  seed: string
  primary: string
  onPrimary: string
  primaryContainer: string
  onPrimaryContainer: string
  primaryContainerSoft: string
  inversePrimary: string
  secondary: string
  onSecondary: string
  secondaryContainer: string
  onSecondaryContainer: string
  tertiary: string
  onTertiary: string
  tertiaryContainer: string
  onTertiaryContainer: string
  error: string
  onError: string
  errorContainer: string
  onErrorContainer: string
  success: string
  onSuccess: string
  successContainer: string
  onSuccessContainer: string
  warning: string
  onWarning: string
  warningContainer: string
  onWarningContainer: string
  surface: string
  surfaceDim: string
  surfaceContainerLowest: string
  surfaceContainerLow: string
  surfaceContainer: string
  surfaceContainerHigh: string
  surfaceContainerHighest: string
  onSurface: string
  onSurfaceVariant: string
  outline: string
  outlineVariant: string
  outlineSubtle: string
  scrimSoft: string
  surfaceGlass: string
  navGlass: string
  inverseSurface: string
  inverseOnSurface: string
  shadowElev: string
  shadowNav: string
}

interface Lab {
  L: number
  a: number
  b: number
}

interface Lch {
  L: number
  C: number
  h: number
}

const clamp01 = (v: number) => Math.min(1, Math.max(0, v))

export function hexToRgb(hex: string): [number, number, number] | null {
  const m = /^#?([0-9a-f]{6})$/i.exec(hex.trim())
  if (!m) return null
  const n = parseInt(m[1], 16)
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255]
}

export function rgbToHex(r: number, g: number, b: number): string {
  return `#${[r, g, b]
    .map((v) =>
      Math.round(clamp01(v / 255) * 255)
        .toString(16)
        .padStart(2, '0')
    )
    .join('')
    .toUpperCase()}`
}

export function isValidHexColor(v: string): boolean {
  return /^#[0-9a-f]{6}$/i.test(v.trim())
}

function hexToRgba(hex: string, alpha: number): string {
  const rgb = hexToRgb(hex) ?? [14, 19, 20]
  return `rgba(${rgb[0]}, ${rgb[1]}, ${rgb[2]}, ${alpha})`
}

const lin = (c: number) => {
  const v = c / 255
  return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4)
}

const gam = (v: number) => (v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055)

const WHITE = [0.95047, 1, 1.08883]
const fLab = (t: number) => (t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116)
const fLabInv = (t: number) => (t > 0.2069 ? t * t * t : (t - 16 / 116) / 7.787)

function rgbToLab(r: number, g: number, b: number): Lab {
  const R = lin(r)
  const G = lin(g)
  const B = lin(b)
  const x = (R * 0.4124 + G * 0.3576 + B * 0.1805) / WHITE[0]
  const y = (R * 0.2126 + G * 0.7152 + B * 0.0722) / WHITE[1]
  const z = (R * 0.0193 + G * 0.1192 + B * 0.9505) / WHITE[2]
  const fx = fLab(x)
  const fy = fLab(y)
  const fz = fLab(z)
  return { L: 116 * fy - 16, a: 500 * (fx - fy), b: 200 * (fy - fz) }
}

function labToRgb(lab: Lab): [number, number, number] | null {
  const fy = (lab.L + 16) / 116
  const fx = lab.a / 500 + fy
  const fz = fy - lab.b / 200
  const x = fLabInv(fx) * WHITE[0]
  const y = fLabInv(fy) * WHITE[1]
  const z = fLabInv(fz) * WHITE[2]
  const R = x * 3.2406 + y * -1.5372 + z * -0.4986
  const G = x * -0.9689 + y * 1.8758 + z * 0.0415
  const B = x * 0.0557 + y * -0.204 + z * 1.057
  const out = [R, G, B].map(gam)
  if (out.some((v) => v < -0.002 || v > 1.002)) return null
  return out.map((v) => clamp01(v) * 255) as [number, number, number]
}

function labToLch(lab: Lab): Lch {
  const C = Math.hypot(lab.a, lab.b)
  let h = (Math.atan2(lab.b, lab.a) * 180) / Math.PI
  if (h < 0) h += 360
  return { L: lab.L, C, h }
}

export function tone(L: number, C: number, h: number): string {
  const rad = (h * Math.PI) / 180
  let c = C
  for (let i = 0; i < 40; i++) {
    const rgb = labToRgb({ L, a: c * Math.cos(rad), b: c * Math.sin(rad) })
    if (rgb) return rgbToHex(rgb[0], rgb[1], rgb[2])
    c *= 0.88
  }
  const rgb = labToRgb({ L, a: 0, b: 0 }) ?? [128, 128, 128]
  return rgbToHex(rgb[0], rgb[1], rgb[2])
}

export function onColorFor(hex: string): string {
  const rgb = hexToRgb(hex)
  if (!rgb) return '#000000'
  const lch = labToLch(rgbToLab(rgb[0], rgb[1], rgb[2]))
  return lch.L > 60 ? tone(10, Math.min(lch.C, 24), lch.h) : tone(100, 0, lch.h)
}

type Tones = Record<
  | 'primary'
  | 'onPrimary'
  | 'primaryContainer'
  | 'onPrimaryContainer'
  | 'inversePrimary'
  | 'secondary'
  | 'onSecondary'
  | 'secondaryContainer'
  | 'onSecondaryContainer'
  | 'tertiary'
  | 'onTertiary'
  | 'tertiaryContainer'
  | 'onTertiaryContainer'
  | 'surface'
  | 'surfaceDim'
  | 'surfaceContainerLowest'
  | 'surfaceContainerLow'
  | 'surfaceContainer'
  | 'surfaceContainerHigh'
  | 'surfaceContainerHighest'
  | 'onSurface'
  | 'onSurfaceVariant'
  | 'outline'
  | 'outlineVariant'
  | 'inverseSurface'
  | 'inverseOnSurface',
  number
>

const LIGHT_TONES: Tones = {
  primary: 40,
  onPrimary: 100,
  primaryContainer: 90,
  onPrimaryContainer: 10,
  inversePrimary: 80,
  secondary: 40,
  onSecondary: 100,
  secondaryContainer: 90,
  onSecondaryContainer: 10,
  tertiary: 40,
  onTertiary: 100,
  tertiaryContainer: 90,
  onTertiaryContainer: 10,
  surface: 98,
  surfaceDim: 88,
  surfaceContainerLowest: 100,
  surfaceContainerLow: 96,
  surfaceContainer: 94,
  surfaceContainerHigh: 91,
  surfaceContainerHighest: 88,
  onSurface: 10,
  onSurfaceVariant: 30,
  outline: 50,
  outlineVariant: 80,
  inverseSurface: 18,
  inverseOnSurface: 95,
}

const DARK_TONES: Tones = {
  primary: 80,
  onPrimary: 20,
  primaryContainer: 30,
  onPrimaryContainer: 90,
  inversePrimary: 40,
  secondary: 80,
  onSecondary: 20,
  secondaryContainer: 28,
  onSecondaryContainer: 90,
  tertiary: 80,
  onTertiary: 20,
  tertiaryContainer: 28,
  onTertiaryContainer: 90,
  surface: 7,
  surfaceDim: 5,
  surfaceContainerLowest: 4,
  surfaceContainerLow: 11,
  surfaceContainer: 14,
  surfaceContainerHigh: 19,
  surfaceContainerHighest: 24,
  onSurface: 91,
  onSurfaceVariant: 78,
  outline: 60,
  outlineVariant: 30,
  inverseSurface: 90,
  inverseOnSurface: 16,
}

function tonesFor(dark: boolean, contrast: ContrastLevel): Tones {
  const t: Tones = { ...(dark ? DARK_TONES : LIGHT_TONES) }
  if (contrast === 'medium') {
    t.secondary = dark ? 86 : 30
    t.tertiary = dark ? 86 : 30
    if (dark) {
      Object.assign(t, {
        primary: 86,
        onPrimary: 14,
        onPrimaryContainer: 96,
        onSecondaryContainer: 96,
        onTertiaryContainer: 96,
        onSurfaceVariant: 86,
        outline: 72,
        outlineVariant: 48,
      })
    } else {
      Object.assign(t, {
        primary: 30,
        onPrimaryContainer: 14,
        onSecondaryContainer: 14,
        onTertiaryContainer: 14,
        onSurfaceVariant: 22,
        outline: 38,
        outlineVariant: 62,
      })
    }
  } else if (contrast === 'high') {
    t.secondary = dark ? 95 : 20
    t.tertiary = dark ? 95 : 20
    if (dark) {
      Object.assign(t, {
        primary: 95,
        onPrimary: 0,
        primaryContainer: 80,
        onPrimaryContainer: 0,
        secondaryContainer: 80,
        onSecondaryContainer: 0,
        tertiaryContainer: 80,
        onTertiaryContainer: 0,
        onSurface: 100,
        onSurfaceVariant: 95,
        outline: 90,
        outlineVariant: 78,
      })
    } else {
      Object.assign(t, {
        primary: 20,
        onPrimary: 100,
        primaryContainer: 28,
        onPrimaryContainer: 100,
        secondaryContainer: 28,
        onSecondaryContainer: 100,
        tertiaryContainer: 28,
        onTertiaryContainer: 100,
        onSurface: 0,
        onSurfaceVariant: 10,
        outline: 20,
        outlineVariant: 30,
      })
    }
  }
  return t
}

export interface SchemeOptions {
  dark?: boolean
  contrast?: ContrastLevel
  keepChroma?: boolean
}

export function schemeFromSeed(seedHex: string, opts: SchemeOptions = {}): M3EScheme {
  const parsed = hexToRgb(seedHex)
  const rgb = parsed ?? [0, 105, 110]
  const lch = labToLch(rgbToLab(rgb[0], rgb[1], rgb[2]))
  const h = lch.h
  const primaryC = opts.keepChroma ? Math.min(lch.C, 54) : Math.max(36, Math.min(lch.C, 58))
  const secondaryC = opts.keepChroma ? Math.min(lch.C * 0.45, 14) : primaryC / 3
  const tertiaryH = (h + 60) % 360
  const tertiaryC = opts.keepChroma ? Math.min(lch.C * 0.55, 18) : primaryC / 2
  const neutralC = opts.keepChroma ? 1.5 : 3.5
  const neutralVarC = opts.keepChroma ? 3.5 : 7.5

  const P = (L: number) => tone(L, primaryC, h)
  const S = (L: number) => tone(L, secondaryC, h)
  const T = (L: number) => tone(L, tertiaryC, tertiaryH)
  const N = (L: number) => tone(L, neutralC, h)
  const NV = (L: number) => tone(L, neutralVarC, h)

  const dark = Boolean(opts.dark)
  const contrast = opts.contrast ?? 'standard'
  const k = tonesFor(dark, contrast)

  const primary = P(k.primary)
  const surface = N(k.surface)
  const surfaceContainer = N(k.surfaceContainer)
  const surfaceContainerLow = N(k.surfaceContainerLow)
  const outline = NV(k.outline)

  const errorScheme = dark
    ? contrast === 'high'
      ? {
          error: '#FFECE9',
          onError: '#000000',
          errorContainer: '#FFAEA4',
          onErrorContainer: '#220001',
        }
      : {
          error: '#FFB4AB',
          onError: '#690005',
          errorContainer: '#8C1D18',
          onErrorContainer: '#FFDAD6',
        }
    : contrast === 'high'
      ? {
          error: '#600004',
          onError: '#FFFFFF',
          errorContainer: '#98000A',
          onErrorContainer: '#FFFFFF',
        }
      : {
          error: '#BA1A1A',
          onError: '#FFFFFF',
          errorContainer: '#FFDAD6',
          onErrorContainer: '#410002',
        }

  const successScheme = dark
    ? contrast === 'high'
      ? {
          success: '#B7F8CA',
          onSuccess: '#00210B',
          successContainer: '#56C87D',
          onSuccessContainer: '#000000',
        }
      : {
          success: '#72DC93',
          onSuccess: '#003919',
          successContainer: '#114426',
          onSuccessContainer: '#B7F5CA',
        }
    : contrast === 'high'
      ? {
          success: '#003919',
          onSuccess: '#FFFFFF',
          successContainer: '#0A542B',
          onSuccessContainer: '#FFFFFF',
        }
      : {
          success: '#156E3B',
          onSuccess: '#FFFFFF',
          successContainer: '#C8F3D6',
          onSuccessContainer: '#043218',
        }

  const warningScheme = dark
    ? contrast === 'high'
      ? {
          warning: '#FFE1BF',
          onWarning: '#291400',
          warningContainer: '#F4A340',
          onWarningContainer: '#000000',
        }
      : {
          warning: '#FFBA6B',
          onWarning: '#482700',
          warningContainer: '#4B2B00',
          onWarningContainer: '#FFDEB8',
        }
    : contrast === 'high'
      ? {
          warning: '#462600',
          onWarning: '#FFFFFF',
          warningContainer: '#6B3B00',
          onWarningContainer: '#FFFFFF',
        }
      : {
          warning: '#8C4F00',
          onWarning: '#FFFFFF',
          warningContainer: '#FFE6C9',
          onWarningContainer: '#381E00',
        }

  return {
    seed: parsed ? rgbToHex(rgb[0], rgb[1], rgb[2]) : '#00696E',
    primary,
    onPrimary: P(k.onPrimary),
    primaryContainer: P(k.primaryContainer),
    onPrimaryContainer: P(k.onPrimaryContainer),
    primaryContainerSoft: hexToRgba(primary, dark ? 0.15 : 0.1),
    inversePrimary: P(k.inversePrimary),
    secondary: S(k.secondary),
    onSecondary: S(k.onSecondary),
    secondaryContainer: S(k.secondaryContainer),
    onSecondaryContainer: S(k.onSecondaryContainer),
    tertiary: T(k.tertiary),
    onTertiary: T(k.onTertiary),
    tertiaryContainer: T(k.tertiaryContainer),
    onTertiaryContainer: T(k.onTertiaryContainer),
    ...errorScheme,
    ...successScheme,
    ...warningScheme,
    surface,
    surfaceDim: N(k.surfaceDim),
    surfaceContainerLowest: N(k.surfaceContainerLowest),
    surfaceContainerLow,
    surfaceContainer,
    surfaceContainerHigh: N(k.surfaceContainerHigh),
    surfaceContainerHighest: N(k.surfaceContainerHighest),
    onSurface: N(k.onSurface),
    onSurfaceVariant: NV(k.onSurfaceVariant),
    outline,
    outlineVariant: NV(k.outlineVariant),
    outlineSubtle: hexToRgba(
      outline,
      contrast === 'high' ? 0.56 : contrast === 'medium' ? 0.34 : 0.22
    ),
    scrimSoft: dark ? 'rgba(255, 255, 255, 0.08)' : 'rgba(15, 22, 24, 0.07)',
    surfaceGlass: hexToRgba(surface, 0.92),
    navGlass: hexToRgba(dark ? surfaceContainer : surfaceContainerLow, 0.92),
    inverseSurface: N(k.inverseSurface),
    inverseOnSurface: N(k.inverseOnSurface),
    shadowElev: dark
      ? '0 10px 30px rgba(0, 0, 0, 0.42), 0 2px 8px rgba(0, 0, 0, 0.24)'
      : '0 8px 28px rgba(15, 24, 28, 0.1), 0 2px 6px rgba(15, 24, 28, 0.05)',
    shadowNav: dark
      ? '0 14px 36px rgba(0, 0, 0, 0.54), 0 3px 10px rgba(0, 0, 0, 0.32)'
      : '0 12px 34px rgba(15, 24, 28, 0.14), 0 2px 8px rgba(15, 24, 28, 0.06)',
  }
}

export function applySchemeToRoot(root: HTMLElement, s: M3EScheme) {
  const vars: Record<string, string> = {
    '--md-primary': s.primary,
    '--md-on-primary': s.onPrimary,
    '--md-primary-container': s.primaryContainer,
    '--md-on-primary-container': s.onPrimaryContainer,
    '--md-primary-container-soft': s.primaryContainerSoft,
    '--md-inverse-primary': s.inversePrimary,
    '--md-secondary': s.secondary,
    '--md-on-secondary': s.onSecondary,
    '--md-secondary-container': s.secondaryContainer,
    '--md-on-secondary-container': s.onSecondaryContainer,
    '--md-tertiary': s.tertiary,
    '--md-on-tertiary': s.onTertiary,
    '--md-tertiary-container': s.tertiaryContainer,
    '--md-on-tertiary-container': s.onTertiaryContainer,
    '--md-error': s.error,
    '--md-on-error': s.onError,
    '--md-error-container': s.errorContainer,
    '--md-on-error-container': s.onErrorContainer,
    '--md-success': s.success,
    '--md-on-success': s.onSuccess,
    '--md-success-container': s.successContainer,
    '--md-on-success-container': s.onSuccessContainer,
    '--md-warning': s.warning,
    '--md-on-warning': s.onWarning,
    '--md-warning-container': s.warningContainer,
    '--md-on-warning-container': s.onWarningContainer,
    '--md-surface': s.surface,
    '--md-surface-dim': s.surfaceDim,
    '--md-surface-container-lowest': s.surfaceContainerLowest,
    '--md-surface-container-low': s.surfaceContainerLow,
    '--md-surface-container': s.surfaceContainer,
    '--md-surface-container-high': s.surfaceContainerHigh,
    '--md-surface-container-highest': s.surfaceContainerHighest,
    '--md-on-surface': s.onSurface,
    '--md-on-surface-variant': s.onSurfaceVariant,
    '--md-outline': s.outline,
    '--md-outline-variant': s.outlineVariant,
    '--md-outline-subtle': s.outlineSubtle,
    '--md-scrim-soft': s.scrimSoft,
    '--md-surface-glass': s.surfaceGlass,
    '--md-nav-glass': s.navGlass,
    '--md-inverse-surface': s.inverseSurface,
    '--md-inverse-on-surface': s.inverseOnSurface,
    '--md-shadow-elev': s.shadowElev,
    '--md-shadow-nav': s.shadowNav,
  }
  for (const [k, v] of Object.entries(vars)) {
    root.style.setProperty(k, v)
  }
}
