<template>
  <span
    class="m3-loading-wrap"
    role="progressbar"
    :aria-label="label || 'Loading'"
    :style="{ width: `${size}px`, height: `${size}px` }"
  >
    <svg
      :width="size"
      :height="size"
      :viewBox="`0 0 ${size} ${size}`"
      class="m3-loading-svg"
      aria-hidden="true"
    >
      <circle
        v-if="contained"
        :cx="center"
        :cy="center"
        :r="center"
        :fill="containerColor || 'var(--md-primary-container)'"
      />
      <path
        ref="pathRef"
        :fill="color || (contained ? 'var(--md-on-primary-container)' : 'var(--md-primary)')"
      />
    </svg>
  </span>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { LoadingAnimator, morphedShape } from '../../utils/m3eShapes'

const props = withDefaults(
  defineProps<{
    size?: number
    color?: string
    contained?: boolean
    containerColor?: string
    label?: string
  }>(),
  {
    size: 48,
    contained: true,
    color: '',
    containerColor: '',
    label: 'Loading',
  }
)

type SvgPathNode = { setAttribute: (name: string, value: string) => void }
const pathRef = ref<SvgPathNode | null>(null)
const center = computed(() => props.size / 2)
let rafId = 0

function renderFrame(morph: number, rotation: number) {
  const el = pathRef.value
  if (!el) return
  const scale = (props.size * (props.contained ? 0.66 : 0.8)) / 2
  const pts = morphedShape(morph)
  let d = ''
  for (let i = 0; i < pts.length; i++) {
    d += `${(i === 0 ? 'M' : 'L') + (pts[i][0] * scale).toFixed(2)} ${(pts[i][1] * scale).toFixed(
      2
    )}`
  }
  el.setAttribute('d', `${d}Z`)
  el.setAttribute(
    'transform',
    `translate(${center.value} ${center.value}) rotate(${rotation.toFixed(2)})`
  )
}

onMounted(() => {
  const reduced =
    typeof window !== 'undefined' &&
    Boolean(window.matchMedia?.('(prefers-reduced-motion: reduce)').matches)
  if (reduced) {
    renderFrame(0, 0)
    return
  }
  const animator = new LoadingAnimator()
  const loop = (ts: number) => {
    animator.update(ts)
    renderFrame(animator.morph, animator.rotation)
    rafId = requestAnimationFrame(loop)
  }
  rafId = requestAnimationFrame(loop)
})

onUnmounted(() => {
  if (rafId) cancelAnimationFrame(rafId)
})
</script>

<style scoped>
.m3-loading-wrap {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.m3-loading-svg {
  display: block;
  overflow: visible;
}
</style>
