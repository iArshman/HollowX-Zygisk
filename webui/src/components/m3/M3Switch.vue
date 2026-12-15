<template>
  <button
    type="button"
    role="switch"
    class="st-switch"
    :class="[size === 'lg' ? 'st-switch--lg' : 'st-switch--md', { 'is-on': modelValue }]"
    :aria-checked="modelValue"
    :aria-label="ariaLabel"
    :disabled="disabled"
    @click.stop="toggle"
  >
    <span class="st-switch-thumb" :class="{ 'is-on': modelValue }">
      <span
        v-if="size === 'lg' && modelValue"
        class="material-symbols-outlined"
        style="font-size: 14px"
        aria-hidden="true"
      >
        check
      </span>
    </span>
  </button>
</template>

<script setup lang="ts">
const props = withDefaults(
  defineProps<{
    modelValue: boolean
    size?: 'md' | 'lg'
    disabled?: boolean
    ariaLabel?: string
  }>(),
  { size: 'md', ariaLabel: '' }
)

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
.st-switch {
  position: relative;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  border-radius: 9999px;
  background: var(--md-surface-container-highest);
  border: 2px solid var(--md-outline);
  transition:
    background var(--dur-state) var(--ease-state),
    border-color var(--dur-state) var(--ease-state);
}

.st-switch--md {
  width: 48px;
  height: 28px;
}

.st-switch--lg {
  width: 56px;
  height: 32px;
}

.st-switch.is-on {
  background: var(--md-primary);
  border-color: var(--md-primary);
}

.st-switch:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.st-switch-thumb {
  border-radius: 9999px;
  background: var(--md-outline);
  display: flex;
  align-items: center;
  justify-content: center;
  transition:
    transform var(--dur-state) var(--ease-state),
    width var(--dur-state) var(--ease-state),
    height var(--dur-state) var(--ease-state),
    background var(--dur-state) var(--ease-state);
}

.st-switch--md .st-switch-thumb {
  width: 16px;
  height: 16px;
  transform: translateX(4px);
}

.st-switch--md .st-switch-thumb.is-on {
  width: 20px;
  height: 20px;
  transform: translateX(22px);
  background: var(--md-on-primary);
}

.st-switch--lg .st-switch-thumb {
  width: 18px;
  height: 18px;
  transform: translateX(5px);
}

.st-switch--lg .st-switch-thumb.is-on {
  width: 24px;
  height: 24px;
  transform: translateX(26px);
  background: var(--md-on-primary);
  color: var(--md-primary);
}
</style>
