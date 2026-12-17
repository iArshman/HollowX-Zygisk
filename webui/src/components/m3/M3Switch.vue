<template>
  <button
    type="button"
    role="switch"
    class="st-switch"
    :class="[
      size === 'lg' ? 'st-switch--lg' : 'st-switch--md',
      { 'is-on': modelValue, 'is-on-container': tone === 'on-container' },
    ]"
    :aria-checked="modelValue"
    :aria-label="ariaLabel"
    :disabled="disabled"
    @click.stop="toggle"
  >
    <span class="st-switch-thumb" :class="{ 'is-on': modelValue }">
      <span
        v-if="modelValue"
        class="material-symbols-outlined st-switch-ico"
        :style="{ fontSize: size === 'lg' ? '15px' : '13px' }"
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
    tone?: 'default' | 'on-container'
    disabled?: boolean
    ariaLabel?: string
  }>(),
  { size: 'md', tone: 'default', ariaLabel: '' }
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
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-highest);
  border: 2px solid var(--md-outline);
  transition:
    background var(--dur-state) var(--ease-state),
    border-color var(--dur-state) var(--ease-state);
}

.st-switch--md {
  width: 52px;
  height: 30px;
}

.st-switch--lg {
  width: 60px;
  height: 34px;
}

.st-switch.is-on {
  background: var(--md-primary);
  border-color: var(--md-primary);
}

.st-switch.is-on-container:not(.is-on) {
  background: var(--md-surface-container-high);
  border-color: var(--md-outline);
}

.st-switch:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.st-switch-thumb {
  border-radius: var(--md-shape-full);
  background: var(--md-outline);
  display: flex;
  align-items: center;
  justify-content: center;
  transition:
    transform var(--dur-spring) var(--ease-spring),
    width var(--dur-spring) var(--ease-spring),
    height var(--dur-spring) var(--ease-spring),
    background var(--dur-state) var(--ease-state);
}

.st-switch--md .st-switch-thumb {
  width: 16px;
  height: 16px;
  transform: translateX(5px);
}

.st-switch--md .st-switch-thumb.is-on {
  width: 22px;
  height: 22px;
  transform: translateX(24px);
  background: var(--md-on-primary);
  color: var(--md-primary);
}

.st-switch--lg .st-switch-thumb {
  width: 18px;
  height: 18px;
  transform: translateX(6px);
}

.st-switch--lg .st-switch-thumb.is-on {
  width: 26px;
  height: 26px;
  transform: translateX(28px);
  background: var(--md-on-primary);
  color: var(--md-primary);
}

.st-switch-ico {
  font-variation-settings:
    'FILL' 0,
    'wght' 700,
    'GRAD' 0,
    'opsz' 20;
}
</style>
