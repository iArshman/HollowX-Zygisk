<template>
  <Teleport to="body">
    <Transition name="m3-toast">
      <div
        v-if="activeToast"
        :key="activeToast.id"
        class="m3-toast t-body-md"
        :class="`m3-toast--${activeToast.tone}`"
        role="status"
        @click="dismissToast"
      >
        <span>{{ activeToast.text }}</span>
      </div>
    </Transition>
  </Teleport>
</template>

<script setup lang="ts">
import { activeToast, dismissToast } from '../../utils/toast'
</script>

<style scoped>
.m3-toast {
  position: fixed;
  left: 16px;
  right: 16px;
  bottom: calc(var(--nav-height) + var(--safe-bottom) + 12px);
  max-width: 420px;
  margin: 0 auto;
  z-index: 2000;
  padding: 12px 18px;
  border-radius: 14px;
  background: var(--md-surface-container-highest);
  color: var(--md-on-surface);
  border: 1px solid var(--md-outline-subtle);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.35);
  cursor: pointer;
}

.m3-toast--error {
  background: var(--md-error-container);
  color: var(--md-on-error-container);
  border-color: transparent;
}

.m3-toast--success {
  background: var(--md-success-container);
  color: var(--md-on-success-container);
  border-color: transparent;
}

.m3-toast-enter-active,
.m3-toast-leave-active {
  transition:
    opacity 180ms ease,
    transform 240ms var(--ease-enter);
}

.m3-toast-enter-from,
.m3-toast-leave-to {
  opacity: 0;
  transform: translateY(14px);
}
</style>
