<template>
  <div class="m3-seg" role="tablist">
    <button
      v-for="opt in options"
      :key="opt.value"
      type="button"
      role="tab"
      class="m3-seg-item"
      :class="{ active: modelValue === opt.value }"
      :aria-selected="modelValue === opt.value"
      @click="select(opt.value)"
    >
      <Check v-if="modelValue === opt.value" :size="15" :stroke-width="2.6" />
      <span>{{ opt.label }}</span>
    </button>
  </div>
</template>

<script setup lang="ts">
import { Check } from '@lucide/vue'

export interface SegmentedOption {
  value: string
  label: string
}

defineProps<{
  modelValue: string
  options: SegmentedOption[]
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string]
  change: [value: string]
}>()

function select(val: string) {
  emit('update:modelValue', val)
  emit('change', val)
}
</script>

<style scoped>
.m3-seg {
  display: flex;
  width: 100%;
  border-radius: 9999px;
  border: 1px solid var(--md-outline-variant);
  background: var(--md-surface-container-low);
  overflow: hidden;
  min-height: 42px;
}

.m3-seg-item {
  flex: 1;
  min-width: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding: 0 12px;
  font-size: 13px;
  font-weight: 600;
  color: var(--md-on-surface-variant);
  white-space: nowrap;
  position: relative;
  transition:
    background 180ms var(--ease-emphasized),
    color 180ms var(--ease-emphasized);
}

.m3-seg-item + .m3-seg-item::before {
  content: '';
  position: absolute;
  left: 0;
  top: 8px;
  bottom: 8px;
  width: 1px;
  background: var(--md-outline-variant);
}

.m3-seg-item.active {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
}

.m3-seg-item.active::before,
.m3-seg-item.active + .m3-seg-item::before {
  opacity: 0;
}
</style>
