<template>
  <Teleport to="body">
    <Transition name="m3-toast">
      <div
        v-if="activeToast"
        :key="activeToast.id"
        class="m3-toast"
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
  max-width: 480px;
  margin: 0 auto;
  z-index: 2000;
  padding: 13px 18px;
  border-radius: 14px;
  background: #232830;
  color: #f3f6fa;
  font-size: 14px;
  font-weight: 500;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.28);
  cursor: pointer;
}

:root.dark .m3-toast {
  background: #e3e8f0;
  color: #141820;
}

.m3-toast--error {
  background: var(--md-error);
  color: #ffffff;
}

.m3-toast-enter-active,
.m3-toast-leave-active {
  transition:
    opacity 180ms ease,
    transform 220ms var(--ease-emphasized);
}

.m3-toast-enter-from,
.m3-toast-leave-to {
  opacity: 0;
  transform: translateY(14px);
}
</style>
