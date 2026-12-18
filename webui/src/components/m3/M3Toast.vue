<template>
  <Teleport to="body">
    <Transition name="m3-toast">
      <div
        v-if="activeToast"
        :key="activeToast.id"
        class="m3-toast t-body-md"
        :class="`m3-toast--${activeToast.tone}`"
        role="status"
        aria-live="polite"
        @click="dismissToast"
      >
        <span class="material-symbols-outlined is-filled m3-toast-ico" aria-hidden="true">
          {{
            activeToast.tone === 'success'
              ? 'check_circle'
              : activeToast.tone === 'error'
                ? 'error'
                : 'info'
          }}
        </span>
        <span class="m3-toast-msg">{{ activeToast.text }}</span>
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
  max-width: 440px;
  margin: 0 auto;
  z-index: 2000;
  padding: 13px 18px;
  border-radius: var(--md-shape-full);
  background: var(--md-inverse-surface);
  color: var(--md-inverse-on-surface);
  box-shadow: var(--md-shadow-elev);
  display: flex;
  align-items: center;
  gap: 10px;
  cursor: pointer;
  transition: transform var(--dur-fast) var(--ease-state);
}

.m3-toast:active {
  transform: scale(0.97);
}

.m3-toast-ico {
  font-size: 20px;
  flex-shrink: 0;
  animation: m3-pop-in var(--dur-spring) var(--ease-spring) both;
}

.m3-toast-msg {
  min-width: 0;
  flex: 1;
  font-weight: 500;
}

.m3-toast--error {
  background: var(--md-error-container);
  color: var(--md-on-error-container);
}

.m3-toast--success {
  background: var(--md-success-container);
  color: var(--md-on-success-container);
}

.m3-toast-enter-active {
  transition:
    opacity 200ms var(--ease-state),
    transform var(--dur-spring) var(--ease-spring);
}

.m3-toast-leave-active {
  transition:
    opacity 160ms var(--ease-exit),
    transform 180ms var(--ease-exit);
}

.m3-toast-enter-from {
  opacity: 0;
  transform: translateY(20px) scale(0.92);
}

.m3-toast-leave-to {
  opacity: 0;
  transform: translateY(10px) scale(0.96);
}
</style>
