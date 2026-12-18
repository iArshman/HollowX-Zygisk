<template>
  <div
    class="m3-wavy-wrap"
    role="progressbar"
    :aria-valuenow="value !== undefined ? Math.round(value * 100) : undefined"
    aria-valuemin="0"
    aria-valuemax="100"
    :aria-label="label || 'Progress'"
  >
    <svg
      v-if="variant === 'circular'"
      :width="size"
      :height="size"
      :viewBox="`0 0 ${size} ${size}`"
      class="m3-wavy-svg"
      aria-hidden="true"
    >
      <path
        ref="trackRef"
        :stroke="trackColor || 'var(--md-surface-container-highest)'"
        fill="none"
        :stroke-width="thickness"
        stroke-linecap="round"
      />
      <path
        ref="activeRef"
        :stroke="color || 'var(--md-primary)'"
        fill="none"
        :stroke-width="thickness"
        stroke-linecap="round"
      />
    </svg>

    <svg
      v-else
      :width="width"
      :height="linearHeight"
      :viewBox="`0 0 ${width} ${linearHeight}`"
      class="m3-wavy-svg m3-wavy-linear"
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <path
        ref="trackRef"
        :stroke="trackColor || 'var(--md-surface-container-highest)'"
        fill="none"
        :stroke-width="thickness"
        stroke-linecap="round"
      />
      <path
        ref="activeRef"
        :stroke="color || 'var(--md-primary)'"
        fill="none"
        :stroke-width="thickness"
        stroke-linecap="round"
      />
      <path
        ref="active2Ref"
        :stroke="color || 'var(--md-primary)'"
        fill="none"
        :stroke-width="thickness"
        stroke-linecap="round"
      />
      <circle
        v-if="value !== undefined"
        :cx="width - thickness / 2 - thickness / 2"
        :cy="linearMid"
        :r="thickness / 2"
        :fill="color || 'var(--md-primary)'"
      />
    </svg>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { arcPath, cubicBezier, wavePath } from '../../utils/m3eShapes'

const props = withDefaults(
  defineProps<{
    variant?: 'linear' | 'circular'
    value?: number
    wavy?: boolean
    width?: number
    size?: number
    thickness?: number
    color?: string
    trackColor?: string
    label?: string
  }>(),
  {
    variant: 'linear',
    value: undefined,
    wavy: true,
    width: 220,
    size: 40,
    thickness: 4,
    color: '',
    trackColor: '',
    label: 'Progress',
  }
)

const LINEAR_CYCLE = 1800
const TRACK_GAP = 4
const LINEAR_WAVELENGTH = 34
const LINEAR_AMPLITUDE = 2.6
const WAVE_SPEED = 36

const ROTATION_MS = 1332
const ROTATIONS_PER_CYCLE = 5
const BASE_ROTATION = 286
const JUMP_ROTATION = 290
const ROTATION_OFFSET = (BASE_ROTATION + JUMP_ROTATION) % 360
const CIRC_WAVELENGTH = 18
const CIRC_AMPLITUDE = 1.4

const l1Head = cubicBezier(0.2, 0, 0.8, 1)
const l1Tail = cubicBezier(0.4, 0, 1, 1)
const l2Head = cubicBezier(0, 0, 0.65, 1)
const l2Tail = cubicBezier(0.1, 0, 0.45, 1)
const circEase = cubicBezier(0.4, 0, 0.2, 1)

const seg = (t: number, from: number, to: number, ease: (x: number) => number) =>
  ease(Math.min(1, Math.max(0, (t - from) / (to - from))))

const linearHeight = computed(() => props.thickness + (props.wavy ? LINEAR_AMPLITUDE * 2 : 0) + 2)
const linearMid = computed(() => linearHeight.value / 2)

type SvgPathNode = { setAttribute: (name: string, value: string) => void }
const activeRef = ref<SvgPathNode | null>(null)
const active2Ref = ref<SvgPathNode | null>(null)
const trackRef = ref<SvgPathNode | null>(null)
let rafId = 0
let startTs = 0

function stepLinear(ms: number) {
  const a = activeRef.value
  const b = active2Ref.value
  const t = trackRef.value
  if (!a || !b || !t) return

  const inset = props.thickness / 2
  const w = props.width - props.thickness
  const gapInset = props.thickness === 4 ? props.thickness / 2 : props.thickness
  const mid = linearMid.value
  const phase = props.wavy ? (-(ms / 1000) * WAVE_SPEED * 2 * Math.PI) / LINEAR_WAVELENGTH : 0
  const ampBase = props.wavy ? LINEAR_AMPLITUDE : 0

  if (props.value !== undefined) {
    const v = Math.min(1, Math.max(0, props.value))
    const amp = v < 0.08 || v > 0.96 ? 0 : ampBase
    const end = inset + w * v
    a.setAttribute('d', wavePath(inset, end, mid, amp, phase, LINEAR_WAVELENGTH))
    b.setAttribute('d', '')
    const trackStart = Math.min(inset + w - props.thickness, end + TRACK_GAP + gapInset)
    t.setAttribute('d', wavePath(v <= 0 ? inset : trackStart, inset + w, mid, 0, 0, 1))
    return
  }

  const c = ms % LINEAR_CYCLE
  const h1 = seg(c, 0, 750, l1Head)
  const t1 = seg(c, 333, 1183, l1Tail)
  const h2 = seg(c, 1000, 1567, l2Head)
  const t2 = seg(c, 1267, 1800, l2Tail)
  const s1: [number, number] = [inset + w * t1, inset + w * h1]
  const s2: [number, number] = [inset + w * t2, inset + w * h2]
  a.setAttribute('d', wavePath(s1[0], s1[1], mid, ampBase, phase, LINEAR_WAVELENGTH))
  b.setAttribute('d', wavePath(s2[0], s2[1], mid, ampBase, phase, LINEAR_WAVELENGTH))

  const segs = [s1, s2].filter((s) => s[1] - s[0] > 0.5).sort((p, q) => p[0] - q[0])
  let cursor = inset
  let d = ''
  for (const s of segs) {
    const to = s[0] - TRACK_GAP - gapInset
    if (to - cursor > 0.5) d += wavePath(cursor, to, mid, 0, 0, 1)
    cursor = Math.max(cursor, s[1] + TRACK_GAP + gapInset)
  }
  if (inset + w - cursor > 0.5) d += wavePath(cursor, inset + w, mid, 0, 0, 1)
  t.setAttribute('d', d)
}

function stepCircular(ms: number) {
  const a = activeRef.value
  const t = trackRef.value
  if (!a || !t) return

  const amp = props.wavy ? CIRC_AMPLITUDE : 0
  const r = props.size / 2 - props.thickness / 2 - amp
  const c = props.size / 2
  const k = Math.max(3, Math.round((2 * Math.PI * r) / CIRC_WAVELENGTH))
  const gapDeg = ((TRACK_GAP + props.thickness) / (2 * Math.PI * r)) * 360
  const phase = props.wavy ? -(ms / 1000) * 2 * Math.PI : 0

  if (props.value !== undefined) {
    const v = Math.min(1, Math.max(0, props.value))
    const sweep = 360 * v
    const useAmp = v < 0.05 || v > 0.95 ? 0 : amp
    a.setAttribute('d', arcPath(c, c, r, -90, -90 + sweep, useAmp, k, phase))
    const trackFrom = -90 + sweep + (v > 0 ? gapDeg : 0)
    const trackTo = 270 - (v < 1 ? gapDeg : 0)
    t.setAttribute('d', v >= 1 ? '' : arcPath(c, c, r, trackFrom, trackTo, 0, k, 0))
    return
  }

  const cycle = ROTATION_MS * ROTATIONS_PER_CYCLE
  const inCycle = ms % cycle
  const rotIndex = Math.floor(inCycle / ROTATION_MS)
  const inRot = inCycle % ROTATION_MS
  const baseRotation = ((BASE_ROTATION * inCycle) / cycle) * ROTATIONS_PER_CYCLE
  const head = seg(inRot, 0, 666, circEase) * JUMP_ROTATION
  const tail = seg(inRot, 666, 1332, circEase) * JUMP_ROTATION
  const offset = (rotIndex * ROTATION_OFFSET) % 360
  const startAngle = tail + offset + baseRotation - 90
  const sweep = Math.max(0.1, head - tail)
  a.setAttribute('d', arcPath(c, c, r, startAngle, startAngle + sweep, amp, k, phase))
  const trackFrom = startAngle + sweep + gapDeg
  const trackTo = startAngle + 360 - gapDeg
  t.setAttribute('d', trackTo - trackFrom > 1 ? arcPath(c, c, r, trackFrom, trackTo, 0, k, 0) : '')
}

onMounted(() => {
  const reduced =
    typeof window !== 'undefined' &&
    Boolean(window.matchMedia?.('(prefers-reduced-motion: reduce)').matches)
  const render = (ms: number) => {
    if (props.variant === 'circular') stepCircular(ms)
    else stepLinear(ms)
  }
  if (reduced) {
    render(450)
    return
  }
  const loop = (ts: number) => {
    if (!startTs) startTs = ts
    render(ts - startTs)
    rafId = requestAnimationFrame(loop)
  }
  rafId = requestAnimationFrame(loop)
})

onUnmounted(() => {
  if (rafId) cancelAnimationFrame(rafId)
})
</script>

<style scoped>
.m3-wavy-wrap {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  max-width: 100%;
}

.m3-wavy-svg {
  display: block;
}

.m3-wavy-linear {
  width: 100%;
  height: auto;
}
</style>
