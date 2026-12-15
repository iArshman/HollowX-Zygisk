<template>
  <div class="hx-app">
    <main class="hx-main">
      <KeepAlive>
        <component :is="activePageComponent" />
      </KeepAlive>
    </main>

    <!-- Native Android Material 3 Navigation Bar (4 Destinations) -->
    <nav class="m3-nav-bar" aria-label="Primary navigation">
      <button
        v-for="item in navItems"
        :key="item.id"
        type="button"
        class="m3-nav-item"
        :class="{ active: activeTab === item.id }"
        :aria-current="activeTab === item.id ? 'page' : undefined"
        @click="switchTab(item.id)"
      >
        <span class="m3-nav-indicator">
          <component :is="item.icon" :size="22" :stroke-width="activeTab === item.id ? 2.4 : 1.9" />
        </span>
        <span class="m3-nav-label">{{ t(item.labelKey) }}</span>
      </button>
    </nav>

    <GlobalProfileSheet v-model="globalSheetOpen" />
    <M3Toast />
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Home, Layers, Settings, Smartphone } from '@lucide/vue'
import HomePage from './pages/HomePage.vue'
import AppsPage from './pages/AppsPage.vue'
import ProfilesPage from './pages/ProfilesPage.vue'
import SettingsPage from './pages/SettingsPage.vue'
import GlobalProfileSheet from './components/sheets/GlobalProfileSheet.vue'
import M3Toast from './components/m3/M3Toast.vue'
import { useConfigStore } from './stores/config'
import { useSettingsStore } from './stores/settings'
import { useNavigationStore, type PageName } from './stores/navigation'
import { usePageNavigation } from './composables/usePageNavigation'
import { useI18n } from './utils/i18n'

const { t } = useI18n()
const configStore = useConfigStore()
const settingsStore = useSettingsStore()
const navStore = useNavigationStore()
const { activeTab, switchTab } = usePageNavigation()

const globalSheetOpen = ref(false)

const navItems: Array<{ id: PageName; labelKey: string; icon: typeof Home }> = [
  { id: 'home', labelKey: 'nav.home', icon: Home },
  { id: 'apps', labelKey: 'nav.apps', icon: Smartphone },
  { id: 'profiles', labelKey: 'nav.profiles', icon: Layers },
  { id: 'settings', labelKey: 'nav.settings', icon: Settings },
]

const pageMap = {
  home: HomePage,
  apps: AppsPage,
  profiles: ProfilesPage,
  settings: SettingsPage,
} as const

const activePageComponent = computed(() => pageMap[activeTab.value])

watch(
  () => navStore.openGlobalModalTrigger,
  () => {
    globalSheetOpen.value = true
  }
)

onMounted(() => {
  settingsStore.loadSettings()
  configStore.bootstrap()
})
</script>

<style scoped>
.hx-app {
  min-height: 100dvh;
  background: var(--md-surface);
  color: var(--md-on-surface);
}

.hx-main {
  min-height: 100dvh;
}

.m3-nav-bar {
  position: fixed;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 100;
  height: calc(var(--nav-height) + var(--safe-bottom));
  padding: 6px 8px calc(8px + var(--safe-bottom));
  background: var(--md-surface-container);
  border-top: 1px solid var(--md-outline-variant);
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  align-items: center;
}

.m3-nav-item {
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  color: var(--md-on-surface-variant);
}

.m3-nav-indicator {
  width: 60px;
  height: 32px;
  border-radius: 9999px;
  display: flex;
  align-items: center;
  justify-content: center;
  transition:
    background 200ms var(--ease-emphasized),
    color 200ms var(--ease-emphasized),
    transform 160ms var(--ease-emphasized);
}

.m3-nav-item:active .m3-nav-indicator {
  transform: scale(0.94);
}

.m3-nav-item.active {
  color: var(--md-on-surface);
}

.m3-nav-item.active .m3-nav-indicator {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
}

.m3-nav-label {
  font-size: 12px;
  font-weight: 600;
  line-height: 1;
  white-space: nowrap;
}
</style>
