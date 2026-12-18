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
        class="material-symbols-outlined st-switch-ico"
        :class="modelValue ? 'st-switch-ico--on' : 'st-switch-ico--off'"
        :style="{ fontSize: size === 'lg' ? '15px' : '13px' }"
        aria-hidden="true"
      >
        {{ modelValue ? 'check' : 'close' }}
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
    border-color var(--dur-state) var(--ease-state),
    transform var(--dur-fast) var(--ease-state);
}

.st-switch--md {
  width: 52px;
  height: 32px;
}

.st-switch--lg {
  width: 60px;
  height: 36px;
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
  position: relative;
  border-radius: var(--md-shape-full);
  background: var(--md-outline);
  color: var(--md-surface-container-highest);
  display: flex;
  align-items: center;
  justify-content: center;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2);
  transition:
    transform var(--dur-spring) var(--ease-spring),
    width var(--dur-spring) var(--ease-spring),
    height var(--dur-spring) var(--ease-spring),
    background var(--dur-state) var(--ease-state),
    color var(--dur-state) var(--ease-state);
}

.st-switch--md .st-switch-thumb {
  width: 18px;
  height: 18px;
  transform: translateX(5px);
}

.st-switch--md .st-switch-thumb.is-on {
  width: 24px;
  height: 24px;
  transform: translateX(22px);
  background: var(--md-on-primary);
  color: var(--md-primary);
}

/* Signature M3 Expressive press squish */
.st-switch--md:active:not(:disabled) .st-switch-thumb {
  width: 24px;
  height: 24px;
  transform: translateX(2px);
}

.st-switch--md:active:not(:disabled) .st-switch-thumb.is-on {
  width: 28px;
  height: 26px;
  transform: translateX(18px);
}

.st-switch--lg .st-switch-thumb {
  width: 20px;
  height: 20px;
  transform: translateX(6px);
}

.st-switch--lg .st-switch-thumb.is-on {
  width: 28px;
  height: 28px;
  transform: translateX(26px);
  background: var(--md-on-primary);
  color: var(--md-primary);
}

.st-switch--lg:active:not(:disabled) .st-switch-thumb {
  width: 26px;
  height: 26px;
  transform: translateX(3px);
}

.st-switch--lg:active:not(:disabled) .st-switch-thumb.is-on {
  width: 32px;
  height: 28px;
  transform: translateX(22px);
}

.st-switch-ico {
  font-variation-settings:
    'FILL' 0,
    'wght' 700,
    'GRAD' 0,
    'opsz' 20;
  transition:
    transform var(--dur-spring) var(--ease-spring),
    opacity var(--dur-fast) var(--ease-state);
}

.st-switch-ico--off {
  opacity: 0.72;
  transform: scale(0.85);
}

.st-switch-ico--on {
  opacity: 1;
  transform: scale(1);
}
</style>
