<template>
  <header class="st-topbar" :class="{ 'is-scrolled': isScrolled }">
    <div v-if="!title" class="st-topbar-brand">
      <M3ShapeBadge
        :shape="isEngineLive ? 'cookie9' : 'pentagon'"
        :size="46"
        :bg="isEngineLive ? 'var(--md-primary-container)' : 'var(--md-surface-container-high)'"
        :fg="isEngineLive ? 'var(--md-on-primary-container)' : 'var(--md-on-surface-variant)'"
        animated
        :slow-spin="isEngineLive"
      >
        <span
          class="material-symbols-outlined is-filled"
          style="font-size: 21px"
          aria-hidden="true"
        >
          shield_person
        </span>
      </M3ShapeBadge>
      <div class="st-brand-text">
        <div class="st-brand-line">
          <h1 class="t-headline-md st-brand-title">HollowX</h1>
          <span class="st-ver-pill t-mono-sm">{{ configStore.moduleVersion || 'v2.0.3' }}</span>
        </div>
        <p class="t-body-sm st-brand-sub">Device Identity &amp; Privacy</p>
      </div>
    </div>

    <div v-else class="st-topbar-page">
      <h1 class="t-headline-lg st-page-title truncate">{{ title }}</h1>
      <p v-if="subtitle" class="t-body-sm st-brand-sub truncate">{{ subtitle }}</p>
    </div>

    <button
      v-if="!hideReboot"
      type="button"
      class="st-icon-circle reboot-btn"
      :class="{ 'is-pending': ssaidStore.pendingReboot }"
      :aria-label="ssaidStore.pendingReboot ? 'Restart phone (pending changes)' : 'Restart phone'"
      @click="rebootConfirmOpen = true"
    >
      <span class="material-symbols-outlined" style="font-size: 21px" aria-hidden="true">
        restart_alt
      </span>
      <span v-if="ssaidStore.pendingReboot" class="reboot-dot" aria-hidden="true" />
    </button>
  </header>

  <M3Sheet
    v-model="rebootConfirmOpen"
    title="Restart Phone"
    subtitle="Apply pending privacy &amp; ID changes"
  >
    <p class="t-body-md reboot-copy">
      Most phone profiles and app shields work right away when you reopen the app. A restart is only
      needed after changing a Permanent App ID or System Stealth settings.
    </p>
    <template #footer>
      <button
        type="button"
        class="st-pill-btn st-pill-btn--surface st-pill-btn--lg"
        @click="rebootConfirmOpen = false"
      >
        Cancel
      </button>
      <button
        type="button"
        class="st-pill-btn st-pill-btn--error st-pill-btn--lg"
        @click="confirmReboot"
      >
        Restart Now
      </button>
    </template>
  </M3Sheet>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import M3Sheet from './M3Sheet.vue'
import M3ShapeBadge from './M3ShapeBadge.vue'
import { useConfigStore } from '../../stores/config'
import { useSsaidStore } from '../../stores/ssaid'
import { rebootAndroidDevice } from '../../utils/hardwareProps'
import { showToast } from '../../utils/toast'

defineProps<{
  title?: string
  subtitle?: string
  hideReboot?: boolean
}>()

const configStore = useConfigStore()
const ssaidStore = useSsaidStore()
const rebootConfirmOpen = ref(false)
const isScrolled = ref(false)

const isEngineLive = computed(
  () =>
    !ssaidStore.safeMode &&
    (configStore.isGlobalEnabled ||
      configStore.configuredPackages.length > 0 ||
      ssaidStore.targetCount > 0)
)

function onScroll() {
  isScrolled.value = window.scrollY > 10
}

onMounted(() => {
  onScroll()
  window.addEventListener('scroll', onScroll, { passive: true })
})

onUnmounted(() => {
  window.removeEventListener('scroll', onScroll)
})

async function confirmReboot() {
  rebootConfirmOpen.value = false
  showToast('Rebooting device...')
  try {
    await rebootAndroidDevice()
  } catch {
    showToast('Reboot command failed', 'error')
  }
}
</script>

<style scoped>
.st-topbar {
  position: sticky;
  top: 0;
  z-index: 20;
  background: var(--md-surface-glass);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  border-bottom: 1px solid transparent;
  padding: calc(14px + var(--safe-top)) 16px 12px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  transition:
    background var(--dur-state) var(--ease-state),
    border-color var(--dur-state) var(--ease-state),
    box-shadow var(--dur-state) var(--ease-state);
}

.st-topbar.is-scrolled {
  background: var(--md-nav-glass);
  border-bottom-color: var(--md-outline-subtle);
}

@media (min-width: 840px) {
  .st-topbar {
    padding: calc(18px + var(--safe-top)) 24px 14px;
  }
}

.st-topbar-brand {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.st-topbar-page {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  flex: 1;
}

.st-brand-text {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.st-brand-line {
  display: flex;
  align-items: center;
  gap: 8px;
}

.st-brand-title {
  margin: 0;
  color: var(--md-on-surface);
  line-height: 1.15;
}

.st-ver-pill {
  padding: 2px 9px;
  border-radius: var(--md-shape-full);
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
  font-weight: 600;
}

.st-page-title {
  margin: 0;
  color: var(--md-on-surface);
  line-height: 1.15;
}

.st-brand-sub {
  margin: 0;
  color: var(--md-on-surface-variant);
}

.reboot-btn {
  position: relative;
}

.reboot-btn.is-pending {
  background: var(--md-warning-container);
  color: var(--md-on-warning-container);
}

.reboot-dot {
  position: absolute;
  top: 9px;
  right: 9px;
  width: 8px;
  height: 8px;
  border-radius: 9999px;
  background: var(--md-warning);
  border: 1.5px solid var(--md-warning-container);
}

.reboot-dot::after {
  content: '';
  position: absolute;
  inset: -2px;
  border-radius: 9999px;
  background: var(--md-warning);
  animation: m3-pulse-ring 2s var(--ease-enter) infinite;
}

.reboot-copy {
  margin: 0;
  color: var(--md-on-surface-variant);
}
</style>
