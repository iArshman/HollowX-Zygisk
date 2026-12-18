<template>
  <span
    class="m3-shape-badge"
    :class="{ 'is-animated': animated, 'is-spinning': slowSpin }"
    :style="{ width: `${size}px`, height: `${size}px`, color: fg || undefined }"
  >
    <svg class="m3-shape-bg" :viewBox="`0 0 ${def.viewBox} ${def.viewBox}`" aria-hidden="true">
      <path :d="def.d" :fill="bg || 'currentColor'" />
    </svg>
    <span class="m3-shape-content">
      <slot />
    </span>
  </span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { EXPRESSIVE_SHAPES, type ExpressiveShapeName } from '../../utils/m3eShapes'

const props = withDefaults(
  defineProps<{
    shape?: ExpressiveShapeName
    size?: number
    bg?: string
    fg?: string
    animated?: boolean
    slowSpin?: boolean
  }>(),
  {
    shape: 'cookie9',
    size: 48,
    bg: 'var(--md-primary-container)',
    fg: 'var(--md-on-primary-container)',
    animated: false,
    slowSpin: false,
  }
)

const def = computed(() => EXPRESSIVE_SHAPES[props.shape] ?? EXPRESSIVE_SHAPES.cookie9)
</script>

<style scoped>
.m3-shape-badge {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  transition: transform var(--dur-spring) var(--ease-spring);
}

.m3-shape-bg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  display: block;
  transition:
    transform var(--dur-spring-slow) var(--ease-spring),
    fill var(--dur-state) var(--ease-state);
}

.m3-shape-badge.is-animated:hover .m3-shape-bg {
  transform: rotate(16deg) scale(1.05);
}

.m3-shape-badge.is-spinning .m3-shape-bg {
  animation: m3-shape-drift 28s linear infinite;
}

.m3-shape-content {
  position: relative;
  z-index: 1;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  line-height: 1;
}

@keyframes m3-shape-drift {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}

:root[data-motion='standard'] .m3-shape-badge.is-spinning .m3-shape-bg {
  animation: none;
}

@media (prefers-reduced-motion: reduce) {
  .m3-shape-badge.is-spinning .m3-shape-bg {
    animation: none;
  }
}
</style>
