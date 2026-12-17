<template>
  <div class="st-seg" role="tablist">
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
      <span
        v-if="opt.icon"
        class="material-symbols-outlined"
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
export interface SegmentedOption {
  value: string
  label: string
  icon?: string
}

defineProps<{
  modelValue: string
  options: SegmentedOption[]
  variant?: 'secondary' | 'primary'
}>()

defineEmits<{ 'update:modelValue': [value: string] }>()
</script>

<style scoped>
.st-seg {
  display: grid;
  grid-auto-flow: column;
  grid-auto-columns: minmax(0, 1fr);
  gap: 4px;
  padding: 4px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
}

.st-seg-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 38px;
  padding: 8px 14px;
  border-radius: var(--md-shape-full);
  color: var(--md-on-surface-variant);
  transition:
    background var(--dur-spring) var(--ease-spring),
    color var(--dur-state) var(--ease-state),
    transform var(--dur-state) var(--ease-state);
}

.st-seg-btn:active {
  transform: scale(0.97);
}

.st-seg-btn.is-active {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
}

.st-seg-btn--primary.is-active {
  background: var(--md-primary);
  color: var(--md-on-primary);
}
</style>
