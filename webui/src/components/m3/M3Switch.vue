<template>
  <button
    type="button"
    role="switch"
    class="m3-switch-hit"
    :aria-checked="modelValue"
    :aria-label="ariaLabel"
    :disabled="disabled"
    @click.stop="toggle"
  >
    <span class="m3-switch-track" :class="{ 'is-on': modelValue }">
      <span class="m3-switch-thumb" :class="{ 'is-on': modelValue }">
        <Check v-if="modelValue" :size="14" :stroke-width="3" />
      </span>
    </span>
  </button>
</template>

<script setup lang="ts">
import { Check } from '@lucide/vue'

const props = defineProps<{
  modelValue: boolean
  disabled?: boolean
  ariaLabel?: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  change: [value: boolean]
}>()

function toggle() {
  if (props.disabled) return
  const next = !props.modelValue
  emit('update:modelValue', next)
  emit('change', next)
}
</script>

<style scoped>
.m3-switch-hit {
  min-width: 56px;
  min-height: 44px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.m3-switch-hit:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.m3-switch-track {
  width: 52px;
  height: 32px;
  border-radius: 9999px;
  background: var(--md-surface-container-highest);
  border: 2px solid var(--md-outline);
  display: flex;
  align-items: center;
  padding: 2px;
  transition:
    background 180ms var(--ease-emphasized),
    border-color 180ms var(--ease-emphasized);
}

.m3-switch-track.is-on {
  background: var(--md-primary);
  border-color: var(--md-primary);
}

.m3-switch-thumb {
  width: 16px;
  height: 16px;
  margin-left: 4px;
  border-radius: 9999px;
  background: var(--md-outline);
  color: var(--md-primary);
  display: flex;
  align-items: center;
  justify-content: center;
  transition:
    transform 200ms var(--ease-emphasized),
    width 180ms var(--ease-emphasized),
    height 180ms var(--ease-emphasized),
    margin 180ms var(--ease-emphasized),
    background 180ms var(--ease-emphasized);
}

.m3-switch-thumb.is-on {
  width: 24px;
  height: 24px;
  margin-left: 0;
  transform: translateX(20px);
  background: var(--md-on-primary);
  color: var(--md-primary);
}
</style>
