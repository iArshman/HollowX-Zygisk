<template>
  <div class="app-root">
    <!-- Full-page Contextual App Spoofing Config Screen -->
    <AppSpoofingConfigView v-if="navStore.editingApp" :app="navStore.editingApp" />

    <!-- Main 4-Tab Expressive Shell -->
    <template v-else>
      <div class="st-shell">
        <StatusPage v-if="navStore.currentPage === 'status'" />
        <AppsPage v-else-if="navStore.currentPage === 'apps'" />
        <IdentityPage v-else-if="navStore.currentPage === 'identity'" />
        <SettingsPage v-else />
      </div>

      <!-- Native Material 3 Expressive Bottom Navigation Bar -->
      <nav aria-label="Primary navigation" class="st-bottom-nav">
        <button
          v-for="tab in navTabs"
          :key="tab.id"
          type="button"
          class="st-nav-item"
          :class="{ 'is-active': navStore.currentPage === tab.id }"
          :aria-current="navStore.currentPage === tab.id ? 'page' : undefined"
          @click="navStore.navigateTo(tab.id)"
        >
          <span class="st-nav-pill">
            <span
              class="material-symbols-outlined"
              :class="{ 'is-filled': navStore.currentPage === tab.id }"
              style="font-size: 22px"
              aria-hidden="true"
            >
              {{ tab.icon }}
            </span>
          </span>
          <span class="t-label-md st-nav-label">{{ tab.label }}</span>
        </button>
      </nav>
    </template>

    <!-- Shared Global & Health Sheets -->
    <GlobalProfileSheet v-model="globalSheetOpen" />
    <HealthLogsSheet v-model="healthSheetOpen" />
    <M3Toast />
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import StatusPage from './pages/StatusPage.vue'
import AppsPage from './pages/AppsPage.vue'
import IdentityPage from './pages/IdentityPage.vue'
import SettingsPage from './pages/SettingsPage.vue'
import AppSpoofingConfigView from './components/sheets/AppSpoofingConfigView.vue'
import GlobalProfileSheet from './components/sheets/GlobalProfileSheet.vue'
import HealthLogsSheet from './components/sheets/HealthLogsSheet.vue'
import M3Toast from './components/m3/M3Toast.vue'
import { useConfigStore } from './stores/config'
import { useAppsStore } from './stores/apps'
import { useSettingsStore } from './stores/settings'
import { useSsaidStore } from './stores/ssaid'
import { useNavigationStore, type PageName } from './stores/navigation'

const configStore = useConfigStore()
const appsStore = useAppsStore()
const settingsStore = useSettingsStore()
const ssaidStore = useSsaidStore()
const navStore = useNavigationStore()

const globalSheetOpen = ref(false)
const healthSheetOpen = ref(false)

const navTabs: { id: PageName; label: string; icon: string }[] = [
  { id: 'status', label: 'Status', icon: 'dashboard' },
  { id: 'apps', label: 'Apps', icon: 'apps' },
  { id: 'identity', label: 'Identity', icon: 'devices' },
  { id: 'settings', label: 'Settings', icon: 'settings' },
]

watch(
  () => navStore.openGlobalSheetTrigger,
  () => {
    globalSheetOpen.value = true
  }
)

watch(
  () => navStore.openHealthSheetTrigger,
  () => {
    healthSheetOpen.value = true
  }
)

onMounted(async () => {
  navStore.initHistoryBridge()
  settingsStore.loadSettings()
  await Promise.all([
    configStore.bootstrap(),
    ssaidStore.refresh(),
    appsStore.ensureUserAppsLoaded(),
  ])
})
</script>

<style scoped>
.app-root {
  min-height: 100dvh;
  width: 100%;
  background: var(--md-surface);
  color: var(--md-on-surface);
}

.st-bottom-nav {
  position: fixed;
  bottom: 0;
  left: 50%;
  transform: translateX(-50%);
  z-index: 30;
  width: 100%;
  max-width: 460px;
  background: var(--md-surface-container-low);
  border-top: 1px solid var(--md-outline-subtle);
  padding: 8px 8px calc(8px + var(--safe-bottom));
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 4px;
}

.st-nav-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  padding: 4px 0;
  color: var(--md-on-surface-variant);
  transition: color var(--dur-state) var(--ease-state);
}

.st-nav-item.is-active {
  color: var(--md-on-surface);
}

.st-nav-pill {
  padding: 4px 20px;
  border-radius: 9999px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  transition:
    background var(--dur-state) var(--ease-state),
    color var(--dur-state) var(--ease-state);
}

.st-nav-item.is-active .st-nav-pill {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
}

.st-nav-label {
  color: inherit;
}
</style>
