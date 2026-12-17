<template>
  <header class="st-topbar">
    <div v-if="!title" class="st-topbar-brand">
      <div class="st-brand-badge">
        <span
          class="material-symbols-outlined is-filled"
          style="font-size: 22px"
          aria-hidden="true"
        >
          shield_person
        </span>
      </div>
      <div class="st-brand-text">
        <h1 class="t-headline-md st-brand-title">HollowX</h1>
        <p class="t-body-sm st-brand-sub">
          {{ configStore.moduleVersion || 'v2.0.2' }} • KernelSU Zygisk
        </p>
      </div>
    </div>

    <div v-else class="st-topbar-page">
      <h1 class="t-headline-lg st-page-title truncate">{{ title }}</h1>
      <p v-if="subtitle" class="t-body-sm st-brand-sub truncate">{{ subtitle }}</p>
    </div>

    <button
      v-if="!hideReboot"
      type="button"
      class="st-icon-circle"
      aria-label="Reboot device"
      @click="rebootConfirmOpen = true"
    >
      <span class="material-symbols-outlined" style="font-size: 20px" aria-hidden="true">
        restart_alt
      </span>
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
        class="st-pill-btn st-pill-btn--surface"
        @click="rebootConfirmOpen = false"
      >
        Cancel
      </button>
      <button type="button" class="st-pill-btn st-pill-btn--error" @click="confirmReboot">
        Reboot Now
      </button>
    </template>
  </M3Sheet>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import M3Sheet from './M3Sheet.vue'
import { useConfigStore } from '../../stores/config'
import { rebootAndroidDevice } from '../../utils/hardwareProps'
import { showToast } from '../../utils/toast'

defineProps<{
  title?: string
  subtitle?: string
  hideReboot?: boolean
}>()

const configStore = useConfigStore()
const rebootConfirmOpen = ref(false)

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
  background: var(--md-surface);
  padding: calc(16px + var(--safe-top)) 16px 12px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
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
  width: 40px;
  height: 40px;
  border-radius: 12px;
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.st-brand-text {
  min-width: 0;
}

.st-brand-title {
  margin: 0;
  color: var(--md-on-surface);
  line-height: 1.2;
}

.st-page-title {
  margin: 0;
  color: var(--md-on-surface);
  line-height: 1.2;
}

.st-brand-sub {
  margin: 0;
  color: var(--md-on-surface-variant);
}

.reboot-copy {
  margin: 0;
  color: var(--md-on-surface-variant);
}
</style>
