<template>
  <header class="st-topbar">
    <div v-if="!title" class="st-topbar-brand">
      <div class="st-brand-badge" :class="{ 'is-live': isEngineLive }">
        <span
          class="material-symbols-outlined is-filled"
          style="font-size: 22px"
          aria-hidden="true"
        >
          shield_person
        </span>
      </div>
      <div class="st-brand-text">
        <div class="st-brand-line">
          <h1 class="t-headline-md st-brand-title">HollowX</h1>
          <span class="st-ver-pill t-mono-sm">{{ configStore.moduleVersion || 'v2.0.2' }}</span>
        </div>
        <p class="t-body-sm st-brand-sub">Zygisk Identity Engine</p>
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
      :aria-label="ssaidStore.pendingReboot ? 'Reboot device (pending changes)' : 'Reboot device'"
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
    title="Reboot Device"
    subtitle="Applies Android ID (SSAID) & Stealth changes"
  >
    <p class="t-body-md reboot-copy">
      Device properties &amp; carrier spoofing apply immediately on app restart. Reboot is only
      required after changing per-app Android IDs (SSAID) or Stealth Hardening flags.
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
        Reboot Now
      </button>
    </template>
  </M3Sheet>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import M3Sheet from './M3Sheet.vue'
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

const isEngineLive = computed(
  () =>
    !ssaidStore.safeMode &&
    (configStore.isGlobalEnabled ||
      configStore.configuredPackages.length > 0 ||
      ssaidStore.targetCount > 0)
)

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
  backdrop-filter: blur(18px);
  -webkit-backdrop-filter: blur(18px);
  padding: calc(14px + var(--safe-top)) 16px 12px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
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

.st-brand-badge {
  width: 44px;
  height: 44px;
  border-radius: 15px;
  background: var(--md-surface-container-high);
  color: var(--md-on-surface-variant);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  transition:
    background var(--dur-spring) var(--ease-spring),
    color var(--dur-spring) var(--ease-spring),
    border-radius var(--dur-spring) var(--ease-spring);
}

.st-brand-badge.is-live {
  border-radius: 22px 14px 22px 14px;
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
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
  padding: 2px 8px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  color: var(--md-on-surface-variant);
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
  top: 8px;
  right: 8px;
  width: 8px;
  height: 8px;
  border-radius: 9999px;
  background: var(--md-warning);
  border: 1.5px solid var(--md-warning-container);
}

.reboot-copy {
  margin: 0;
  color: var(--md-on-surface-variant);
}
</style>
