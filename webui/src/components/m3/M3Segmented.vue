<template>
  <div
    class="st-seg"
    :class="{ 'st-seg--primary': variant === 'primary' }"
    role="tablist"
    :style="{ '--seg-count': options.length, '--seg-index': activeIndex }"
  >
    <span
      v-if="activeIndex >= 0"
      class="st-seg-indicator"
      :class="{ 'st-seg-indicator--primary': variant === 'primary' }"
      aria-hidden="true"
    />
    <button
      v-for="opt in options"
      :key="opt.value"
      type="button"
      role="tab"
      :aria-selected="modelValue === opt.value"
      class="st-seg-btn t-label-md"
      :class="{
        'is-active': modelValue === opt.value,
        'st-seg-btn--primary': variant === 'primary',
      }"
      @click="$emit('update:modelValue', opt.value)"
    >
      <svg
        v-if="opt.svgPath"
        viewBox="0 0 24 24"
        class="st-seg-ico st-seg-svg"
        width="17"
        height="17"
        aria-hidden="true"
      >
        <path :d="opt.svgPath" fill="currentColor" />
      </svg>
      <span
        v-else-if="opt.icon"
        class="material-symbols-outlined st-seg-ico"
        :class="{ 'is-filled': modelValue === opt.value }"
        style="font-size: 18px"
        aria-hidden="true"
      >
        {{ opt.icon }}
      </span>
      <span class="truncate">{{ opt.label }}</span>
    </button>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

export interface SegmentedOption {
  value: string
  label: string
  icon?: string
  svgPath?: string
}

const props = defineProps<{
  modelValue: string
  options: SegmentedOption[]
  variant?: 'secondary' | 'primary'
}>()

defineEmits<{ 'update:modelValue': [value: string] }>()

const activeIndex = computed(() => props.options.findIndex((opt) => opt.value === props.modelValue))
</script>

<style scoped>
.st-seg {
  position: relative;
  display: grid;
  grid-auto-flow: column;
  grid-auto-columns: minmax(0, 1fr);
  padding: 4px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  isolation: isolate;
}

.st-seg-indicator {
  position: absolute;
  top: 4px;
  bottom: 4px;
  left: 4px;
  width: calc((100% - 8px) / var(--seg-count, 1));
  transform: translateX(calc(var(--seg-index, 0) * 100%));
  border-radius: var(--md-shape-full);
  background: var(--md-secondary-container);
  box-shadow: 0 1px 4px rgba(0, 0, 0, 0.12);
  pointer-events: none;
  z-index: 0;
  transition:
    transform var(--dur-spring) var(--ease-spatial),
    background var(--dur-state) var(--ease-state);
}

.st-seg-indicator--primary {
  background: var(--md-primary);
}

.st-seg-btn {
  position: relative;
  z-index: 1;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 40px;
  padding: 8px 12px;
  border-radius: var(--md-shape-full);
  color: var(--md-on-surface-variant);
  transition:
    color var(--dur-state) var(--ease-state),
    transform var(--dur-fast) var(--ease-state);
}

.st-seg-btn:hover:not(.is-active) {
  color: var(--md-on-surface);
}

.st-seg-btn:active {
  transform: scale(0.96);
}

.st-seg-btn.is-active {
  color: var(--md-on-secondary-container);
  font-weight: 700;
}

.st-seg-btn--primary.is-active {
  color: var(--md-on-primary);
}

.st-seg-ico {
  transition: transform var(--dur-spring) var(--ease-spring);
}

.st-seg-btn.is-active .st-seg-ico {
  transform: scale(1.08);
}
</style>
