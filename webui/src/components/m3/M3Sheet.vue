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
            <button type="button" class="st-icon-circle" aria-label="Close" @click="close">
              <span class="material-symbols-outlined" style="font-size: 20px" aria-hidden="true">
                {{ fullHeight ? 'arrow_back' : 'close' }}
              </span>
            </button>
            <div class="m3-sheet-titles">
              <h2 class="t-headline-md m3-sheet-title truncate">{{ title }}</h2>
              <p v-if="subtitle" class="t-body-sm m3-sheet-sub truncate">{{ subtitle }}</p>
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
import { useNavigationStore } from '../../stores/navigation'

const props = defineProps<{
  modelValue: boolean
  title: string
  subtitle?: string
  fullHeight?: boolean
}>()

const emit = defineEmits<{ 'update:modelValue': [value: boolean] }>()
const navStore = useNavigationStore()
let unregisterBack: (() => void) | null = null

function close() {
  emit('update:modelValue', false)
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Escape' && props.modelValue) close()
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      document.addEventListener('keydown', onKeydown)
      document.body.style.overflow = 'hidden'
      if (!unregisterBack) {
        unregisterBack = navStore.registerOverlay(() => {
          unregisterBack = null
          emit('update:modelValue', false)
        })
      }
    } else {
      document.removeEventListener('keydown', onKeydown)
      document.body.style.overflow = ''
      if (unregisterBack) {
        const fn = unregisterBack
        unregisterBack = null
        fn()
      }
    }
  },
  { immediate: true }
)

onUnmounted(() => {
  document.removeEventListener('keydown', onKeydown)
  document.body.style.overflow = ''
  if (unregisterBack) {
    const fn = unregisterBack
    unregisterBack = null
    fn()
  }
})
</script>

<style scoped>
.m3-sheet-backdrop {
  position: fixed;
  inset: 0;
  z-index: 1200;
  background: rgba(6, 10, 12, 0.58);
  backdrop-filter: blur(6px);
  -webkit-backdrop-filter: blur(6px);
  display: flex;
  align-items: flex-end;
  justify-content: center;
}

.m3-sheet-panel {
  width: 100%;
  max-width: 560px;
  max-height: 92dvh;
  background: var(--md-surface);
  border-radius: var(--md-shape-xl) var(--md-shape-xl) 0 0;
  box-shadow: var(--md-shadow-elev);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.m3-sheet-panel--full {
  height: 100dvh;
  max-height: 100dvh;
  border-radius: 0;
  padding-top: var(--safe-top);
}

@media (min-width: 840px) {
  .m3-sheet-backdrop {
    align-items: center;
    padding: 24px;
  }

  .m3-sheet-panel {
    max-width: 620px;
    border-radius: var(--md-shape-xl);
  }

  .m3-sheet-panel--full {
    height: min(88dvh, 840px);
    max-height: 88dvh;
    border-radius: var(--md-shape-xl);
    padding-top: 0;
  }
}

.m3-sheet-handle-wrap {
  display: flex;
  justify-content: center;
  padding: 12px 0 4px;
  cursor: pointer;
}

.m3-sheet-handle {
  width: 40px;
  height: 4px;
  border-radius: var(--md-shape-full);
  background: var(--md-outline);
  opacity: 0.45;
}

.m3-sheet-header {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 16px 14px;
  border-bottom: 1px solid var(--md-outline-subtle);
  flex-shrink: 0;
}

.m3-sheet-titles {
  flex: 1;
  min-width: 0;
}

.m3-sheet-title {
  margin: 0;
  color: var(--md-on-surface);
}

.m3-sheet-sub {
  margin: 2px 0 0;
  color: var(--md-on-surface-variant);
}

.m3-sheet-header-right {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.m3-sheet-body {
  flex: 1;
  overflow-y: auto;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 14px;
  -webkit-overflow-scrolling: touch;
}

.m3-sheet-footer {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 10px;
  padding: 12px 16px calc(12px + var(--safe-bottom));
  border-top: 1px solid var(--md-outline-subtle);
  background: var(--md-surface-container-low);
  flex-shrink: 0;
}

.m3-sheet-enter-active {
  transition: opacity 220ms ease;
}

.m3-sheet-leave-active {
  transition: opacity 180ms ease;
}

.m3-sheet-enter-active .m3-sheet-panel {
  transition: transform var(--dur-enter) var(--ease-enter);
}

.m3-sheet-leave-active .m3-sheet-panel {
  transition: transform var(--dur-exit) var(--ease-exit);
}

.m3-sheet-enter-from,
.m3-sheet-leave-to {
  opacity: 0;
}

.m3-sheet-enter-from .m3-sheet-panel,
.m3-sheet-leave-to .m3-sheet-panel {
  transform: translateY(36px);
}

@media (max-width: 839px) {
  .m3-sheet-enter-from .m3-sheet-panel,
  .m3-sheet-leave-to .m3-sheet-panel {
    transform: translateY(100%);
  }
}
</style>
