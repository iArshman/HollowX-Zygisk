<template>
  <Teleport to="body">
    <Transition name="m3-sheet">
      <div
        v-if="modelValue"
        class="m3-sheet-backdrop"
        role="dialog"
        aria-modal="true"
        @click.self="close"
      >
        <div class="m3-sheet-panel" :class="{ 'm3-sheet-panel--full': fullHeight }">
          <div v-if="!fullHeight" class="m3-sheet-handle-wrap" @click="close">
            <span class="m3-sheet-handle" />
          </div>

          <header class="m3-sheet-header">
            <button type="button" class="hx-icon-btn" aria-label="Close" @click="close">
              <ArrowLeft v-if="fullHeight" :size="22" />
              <X v-else :size="20" />
            </button>
            <div class="m3-sheet-titles">
              <h2 class="m3-sheet-title">{{ title }}</h2>
              <p v-if="subtitle" class="m3-sheet-sub mono">{{ subtitle }}</p>
            </div>
            <div class="m3-sheet-header-right">
              <slot name="header-actions" />
            </div>
          </header>

          <div class="m3-sheet-body">
            <slot />
          </div>

          <footer v-if="$slots.footer" class="m3-sheet-footer">
            <slot name="footer" />
          </footer>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<script setup lang="ts">
import { watch, onUnmounted } from 'vue'
import { ArrowLeft, X } from '@lucide/vue'

const props = defineProps<{
  modelValue: boolean
  title: string
  subtitle?: string
  fullHeight?: boolean
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
}>()

function close() {
  emit('update:modelValue', false)
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Escape' && props.modelValue) {
    close()
  }
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      document.addEventListener('keydown', onKeydown)
      document.body.style.overflow = 'hidden'
    } else {
      document.removeEventListener('keydown', onKeydown)
      document.body.style.overflow = ''
    }
  },
  { immediate: true }
)

onUnmounted(() => {
  document.removeEventListener('keydown', onKeydown)
  document.body.style.overflow = ''
})
</script>

<style scoped>
.m3-sheet-backdrop {
  position: fixed;
  inset: 0;
  z-index: 1200;
  background: rgba(8, 11, 16, 0.56);
  display: flex;
  align-items: flex-end;
  justify-content: center;
}

.m3-sheet-panel {
  width: 100%;
  max-width: 680px;
  max-height: 92dvh;
  background: var(--md-surface);
  border-radius: 28px 28px 0 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  box-shadow: 0 -8px 32px rgba(0, 0, 0, 0.24);
}

.m3-sheet-panel--full {
  height: 100dvh;
  max-height: 100dvh;
  border-radius: 0;
  padding-top: var(--safe-top);
}

.m3-sheet-handle-wrap {
  display: flex;
  justify-content: center;
  padding: 12px 0 4px;
  cursor: pointer;
}

.m3-sheet-handle {
  width: 34px;
  height: 4px;
  border-radius: 9999px;
  background: var(--md-outline);
  opacity: 0.45;
}

.m3-sheet-header {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px 10px 8px;
  border-bottom: 1px solid var(--md-outline-variant);
  flex-shrink: 0;
}

.m3-sheet-titles {
  flex: 1;
  min-width: 0;
}

.m3-sheet-title {
  margin: 0;
  font-size: 18px;
  font-weight: 700;
  letter-spacing: -0.01em;
  color: var(--md-on-surface);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.m3-sheet-sub {
  margin: 2px 0 0;
  font-size: 12px;
  color: var(--md-on-surface-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.m3-sheet-header-right {
  display: flex;
  align-items: center;
  gap: 4px;
  flex-shrink: 0;
}

.m3-sheet-body {
  flex: 1;
  overflow-y: auto;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 16px;
  -webkit-overflow-scrolling: touch;
}

.m3-sheet-footer {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 10px;
  padding: 12px 16px calc(12px + var(--safe-bottom));
  border-top: 1px solid var(--md-outline-variant);
  background: var(--md-surface);
  flex-shrink: 0;
}

/* M3 Emphasized Sheet Motion */
.m3-sheet-enter-active {
  transition: opacity 200ms ease;
}

.m3-sheet-leave-active {
  transition: opacity 160ms ease;
}

.m3-sheet-enter-active .m3-sheet-panel {
  transition: transform 280ms var(--ease-emphasized);
}

.m3-sheet-leave-active .m3-sheet-panel {
  transition: transform 200ms var(--ease-emphasized);
}

.m3-sheet-enter-from,
.m3-sheet-leave-to {
  opacity: 0;
}

.m3-sheet-enter-from .m3-sheet-panel,
.m3-sheet-leave-to .m3-sheet-panel {
  transform: translateY(100%);
}
</style>
