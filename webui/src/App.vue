<template>
  <div class="app-root">
    <Transition name="m3-subview" mode="out-in">
      <!-- Full-page Contextual App Spoofing Config Screen -->
      <AppSpoofingConfigView
        v-if="navStore.editingApp"
        :key="`edit-${navStore.editingApp.packageName}`"
        :app="navStore.editingApp"
      />

      <!-- Main Adaptive 4-Tab Material 3 Expressive Shell -->
      <div v-else key="main-shell" class="app-layout">
        <!-- Expanded Screen Navigation Rail (>= 840px) -->
        <nav aria-label="Primary navigation" class="m3-rail">
          <div class="m3-rail-items">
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
                  class="material-symbols-outlined st-nav-ico"
                  :class="{ 'is-filled': navStore.currentPage === tab.id }"
                  style="font-size: 22px"
                  aria-hidden="true"
                >
                  {{ tab.icon }}
                </span>
                <span v-if="tab.id === 'apps' && activeAppsBadge > 0" class="nav-badge tabular">
                  {{ activeAppsBadge > 99 ? '99+' : activeAppsBadge }}
                </span>
              </span>
              <span class="t-label-md st-nav-label">{{ tab.label }}</span>
            </button>
          </div>
        </nav>

        <div class="st-shell">
          <Transition :name="tabTransitionName" mode="out-in">
            <div :key="navStore.currentPage" class="page-frame">
              <StatusPage v-if="navStore.currentPage === 'status'" />
              <AppsPage v-else-if="navStore.currentPage === 'apps'" />
              <IdentityPage v-else-if="navStore.currentPage === 'identity'" />
              <SettingsPage v-else />
            </div>
          </Transition>
        </div>

        <!-- Compact/Medium Floating Material 3 Expressive Navigation Dock -->
        <div class="m3-dock-wrap">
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
                  class="material-symbols-outlined st-nav-ico"
                  :class="{ 'is-filled': navStore.currentPage === tab.id }"
                  style="font-size: 22px"
                  aria-hidden="true"
                >
                  {{ tab.icon }}
                </span>
                <span v-if="tab.id === 'apps' && activeAppsBadge > 0" class="nav-badge tabular">
                  {{ activeAppsBadge > 99 ? '99+' : activeAppsBadge }}
                </span>
              </span>
              <span class="t-label-md st-nav-label">{{ tab.label }}</span>
            </button>
          </nav>
        </div>
      </div>
    </Transition>

    <!-- Shared Global & Health Sheets -->
    <GlobalProfileSheet v-model="globalSheetOpen" />
    <HealthLogsSheet v-model="healthSheetOpen" />
    <M3Toast />
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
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
const tabTransitionName = ref<'m3-tab-forward' | 'm3-tab-back'>('m3-tab-forward')

const navTabs: { id: PageName; label: string; icon: string }[] = [
  { id: 'status', label: 'Home', icon: 'home' },
  { id: 'apps', label: 'Apps', icon: 'apps' },
  { id: 'identity', label: 'Profiles', icon: 'devices' },
  { id: 'settings', label: 'Settings', icon: 'tune' },
]

const activeAppsBadge = computed(() => {
  const pkgs = new Set<string>(configStore.configuredPackages)
  for (const t of ssaidStore.targets) pkgs.add(t.package)
  return pkgs.size
})

watch(
  () => navStore.currentPage,
  (next, prev) => {
    const nextIdx = navTabs.findIndex((t) => t.id === next)
    const prevIdx = navTabs.findIndex((t) => t.id === prev)
    tabTransitionName.value = nextIdx < prevIdx ? 'm3-tab-back' : 'm3-tab-forward'
  }
)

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

watch(
  () => [navStore.currentPage, Boolean(navStore.editingApp)],
  () => {
    window.scrollTo(0, 0)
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
  overflow-x: clip;
}

:root[data-surface='glass'] .app-root {
  background:
    radial-gradient(
      95% 48% at 12% 0%,
      color-mix(in srgb, var(--md-primary) 16%, transparent) 0%,
      transparent 65%
    ),
    radial-gradient(
      85% 42% at 92% 18%,
      color-mix(in srgb, var(--md-tertiary) 13%, transparent) 0%,
      transparent 62%
    ),
    radial-gradient(
      90% 44% at 50% 100%,
      color-mix(in srgb, var(--md-primary) 11%, transparent) 0%,
      transparent 68%
    ),
    var(--md-surface);
}

.app-layout {
  min-height: 100dvh;
  width: 100%;
  display: flex;
  flex-direction: column;
}

.page-frame {
  width: 100%;
  min-height: 100dvh;
  display: flex;
  flex-direction: column;
}

.m3-rail {
  display: none;
}

.m3-dock-wrap {
  position: fixed;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 30;
  pointer-events: none;
  padding: 0 14px calc(10px + var(--safe-bottom));
  display: flex;
  justify-content: center;
}

.st-bottom-nav {
  pointer-events: auto;
  width: 100%;
  max-width: 460px;
  background: var(--surface-dock);
  backdrop-filter: var(--surface-blur);
  -webkit-backdrop-filter: var(--surface-blur);
  border: 1px solid var(--surface-card-border);
  border-radius: var(--md-shape-full);
  box-shadow: var(--surface-card-shadow), var(--md-shadow-nav);
  padding: 6px 8px;
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 4px;
}

.st-nav-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 3px;
  min-height: 52px;
  padding: 4px 2px;
  border-radius: var(--md-shape-full);
  color: var(--md-on-surface-variant);
  transition: color var(--dur-state) var(--ease-state);
}

.st-nav-item:hover {
  color: var(--md-on-surface);
}

.st-nav-item:hover .st-nav-pill::before {
  opacity: 0.08;
}

.st-nav-item.is-active {
  color: var(--md-on-surface);
}

.st-nav-pill {
  position: relative;
  min-width: 58px;
  height: 32px;
  padding: 0 18px;
  border-radius: var(--md-shape-full);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: visible;
  transition:
    background var(--dur-spring) var(--ease-spring),
    color var(--dur-state) var(--ease-state),
    transform var(--dur-spring-fast) var(--ease-spring-fast),
    padding var(--dur-spring) var(--ease-spring);
}

.st-nav-pill::before {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: inherit;
  background: currentColor;
  opacity: 0;
  pointer-events: none;
  transition: opacity var(--dur-state) var(--ease-state);
}

.st-nav-ico {
  position: relative;
  z-index: 1;
  transition: transform var(--dur-spring) var(--ease-spring);
}

.st-nav-item:active .st-nav-pill {
  transform: scale(0.9);
}

.st-nav-item.is-active .st-nav-pill {
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--md-primary) 16%, transparent);
}

.st-nav-item.is-active .st-nav-ico {
  transform: scale(1.12);
}

.st-nav-label {
  font-size: 11.5px;
  line-height: 14px;
  color: inherit;
  transition:
    font-weight var(--dur-state) var(--ease-state),
    transform var(--dur-spring-fast) var(--ease-spring-fast);
}

.st-nav-item.is-active .st-nav-label {
  font-weight: 700;
  color: var(--md-on-surface);
}

.nav-badge {
  position: absolute;
  top: -3px;
  right: 5px;
  z-index: 2;
  min-width: 17px;
  height: 17px;
  padding: 0 4px;
  border-radius: var(--md-shape-full);
  background: var(--md-primary);
  color: var(--md-on-primary);
  font-size: 10px;
  line-height: 17px;
  font-weight: 700;
  text-align: center;
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.22);
  animation: m3-pop-in var(--dur-spring) var(--ease-spring) both;
}

@media (min-width: 840px) {
  .app-layout {
    flex-direction: row;
    padding-left: 92px;
  }

  .m3-dock-wrap {
    display: none;
  }

  .m3-rail {
    display: flex;
    position: fixed;
    top: 0;
    left: 0;
    bottom: 0;
    width: 92px;
    z-index: 30;
    background: var(--md-surface-container-low);
    border-right: 1px solid var(--md-outline-subtle);
    padding: 24px 10px;
    flex-direction: column;
    align-items: center;
  }

  .m3-rail-items {
    display: flex;
    flex-direction: column;
    gap: 10px;
    width: 100%;
  }
}
</style>
