<template>
  <TopAppBar title="Apps" subtitle="Per-app spoofing & overrides" />

  <main class="st-main">
    <!-- Native M3 Expressive Search Pill -->
    <div class="st-search-pill">
      <span class="material-symbols-outlined search-ico" style="font-size: 20px" aria-hidden="true">
        search
      </span>
      <input
        v-model="searchQuery"
        type="search"
        placeholder="Search apps or package names..."
        autocomplete="off"
      />
      <button
        v-if="searchQuery"
        type="button"
        class="clear-btn"
        aria-label="Clear search"
        @click="searchQuery = ''"
      >
        <span class="material-symbols-outlined" style="font-size: 18px" aria-hidden="true">
          close
        </span>
      </button>
    </div>

    <!-- Expressive Filter Chips -->
    <div class="st-chip-row">
      <button
        type="button"
        class="st-chip"
        :class="{ 'is-active': activeFilter === 'active' }"
        :aria-pressed="activeFilter === 'active'"
        @click="selectFilter('active')"
      >
        <span
          v-if="activeFilter === 'active'"
          class="material-symbols-outlined"
          style="font-size: 16px"
          aria-hidden="true"
        >
          check
        </span>
        <span>Active ({{ activeOverrideCount }})</span>
      </button>

      <button
        type="button"
        class="st-chip"
        :class="{ 'is-active': activeFilter === 'user' }"
        :aria-pressed="activeFilter === 'user'"
        @click="selectFilter('user')"
      >
        <span
          v-if="activeFilter === 'user'"
          class="material-symbols-outlined"
          style="font-size: 16px"
          aria-hidden="true"
        >
          check
        </span>
        <span>User Apps</span>
      </button>

      <button
        type="button"
        class="st-chip"
        :class="{ 'is-active': activeFilter === 'browser' }"
        :aria-pressed="activeFilter === 'browser'"
        @click="selectFilter('browser')"
      >
        <span
          v-if="activeFilter === 'browser'"
          class="material-symbols-outlined"
          style="font-size: 16px"
          aria-hidden="true"
        >
          check
        </span>
        <span>Browsers ({{ browserCount }})</span>
      </button>

      <button
        type="button"
        class="st-chip"
        :class="{ 'is-active': activeFilter === 'system' }"
        :aria-pressed="activeFilter === 'system'"
        @click="selectFilter('system')"
      >
        <span
          v-if="activeFilter === 'system'"
          class="material-symbols-outlined"
          style="font-size: 16px"
          aria-hidden="true"
        >
          check
        </span>
        <span>System Apps</span>
      </button>

      <button
        type="button"
        class="st-chip"
        :class="{ 'is-active': activeFilter === 'all' }"
        :aria-pressed="activeFilter === 'all'"
        @click="selectFilter('all')"
      >
        <span
          v-if="activeFilter === 'all'"
          class="material-symbols-outlined"
          style="font-size: 16px"
          aria-hidden="true"
        >
          check
        </span>
        <span>All</span>
      </button>
    </div>

    <!-- Loading State -->
    <div v-if="appsStore.loading && displayedApps.length === 0" class="apps-empty">
      <span class="material-symbols-outlined" style="font-size: 28px" aria-hidden="true">
        hourglass_top
      </span>
      <p class="t-body-md">Loading installed apps...</p>
    </div>

    <!-- Empty State -->
    <div v-else-if="displayedApps.length === 0" class="apps-empty">
      <span class="material-symbols-outlined" style="font-size: 28px" aria-hidden="true">
        apps
      </span>
      <p class="t-body-md">
        {{
          activeFilter === 'active'
            ? 'No custom per-app overrides yet. Switch to User Apps to configure any app.'
            : 'No apps match your search.'
        }}
      </p>
      <button
        v-if="activeFilter === 'active'"
        type="button"
        class="st-pill-btn st-pill-btn--secondary"
        @click="selectFilter('user')"
      >
        Browse User Apps
      </button>
    </div>

    <!-- Expressive Per-App Cards -->
    <div v-else class="apps-list">
      <div
        v-for="app in visibleApps"
        :key="app.packageName"
        role="button"
        tabindex="0"
        class="app-card"
        @click="navStore.openAppConfig(app)"
        @keydown.enter.prevent="navStore.openAppConfig(app)"
      >
        <div class="app-card-top">
          <div class="app-ident">
            <div class="app-icon-box" :class="iconToneClass(app)">
              <img
                v-if="appIcons[app.packageName] && appIcons[app.packageName] !== 'fallback'"
                :src="appIcons[app.packageName]"
                :alt="app.appName"
                class="app-icon-img"
                @error="onIconError(app.packageName)"
              />
              <span
                v-else
                class="material-symbols-outlined"
                style="font-size: 22px"
                aria-hidden="true"
              >
                {{ fallbackIconFor(app) }}
              </span>
            </div>
            <div class="app-titles">
              <h3 class="t-title-md app-name truncate">{{ app.appName }}</h3>
              <p class="t-mono-md app-pkg truncate">{{ app.packageName }}</p>
            </div>
          </div>

          <M3Switch
            size="md"
            :model-value="hasCustomOverride(app.packageName)"
            :aria-label="`Toggle ${app.appName} override`"
            @click.stop
            @update:model-value="onToggleAppSwitch(app, $event)"
          />
        </div>

        <!-- Active Model & Mode Strip -->
        <div v-if="hasCustomOverride(app.packageName)" class="app-card-strip app-card-strip--pills">
          <span
            v-if="appDeviceLabel(app.packageName)"
            class="mode-pill mode-pill--secondary t-label-md"
          >
            {{ appDeviceLabel(app.packageName) }}
          </span>
          <span
            v-if="hasDeviceOverride(app.packageName)"
            class="mode-pill mode-pill--primary t-label-md"
          >
            Full
          </span>
          <span
            v-if="hasSsaidOverride(app.packageName)"
            class="mode-pill mode-pill--tertiary t-label-md"
          >
            Device ID
          </span>
          <span v-if="appDrmTag(app.packageName)" class="mode-pill mode-pill--primary t-label-md">
            {{ appDrmTag(app.packageName) }}
          </span>
          <span
            v-if="hasBrowserShield(app.packageName)"
            class="mode-pill mode-pill--tertiary t-label-md"
          >
            Browser Shield
          </span>
          <span
            v-if="appCarrierTag(app.packageName)"
            class="mode-pill mode-pill--surface t-label-md"
          >
            {{ appCarrierTag(app.packageName) }}
          </span>
        </div>

        <!-- Global / Default Strip -->
        <div v-else class="app-card-strip app-card-strip--inherit">
          <span class="t-body-sm inherit-text truncate">{{ inheritTextFor(app.packageName) }}</span>
          <span class="t-label-md customize-link">Customize</span>
        </div>
      </div>

      <button
        v-if="displayedApps.length > renderLimit"
        type="button"
        class="st-pill-btn st-pill-btn--surface load-more-btn"
        @click="renderLimit += 60"
      >
        Show More ({{ displayedApps.length - renderLimit }} remaining)
      </button>
    </div>
  </main>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import TopAppBar from '../components/m3/TopAppBar.vue'
import M3Switch from '../components/m3/M3Switch.vue'
import { useAppsStore } from '../stores/apps'
import { useConfigStore } from '../stores/config'
import { useSsaidStore } from '../stores/ssaid'
import { useNavigationStore } from '../stores/navigation'
import { useAppIcons } from '../composables/useAppIcons'
import { OFFLINE_DEVICE_PRESETS, presetToTemplate } from '../utils/offlinePresets'
import { showToast } from '../utils/toast'
import type { InstalledApp } from '../types'

type AppFilter = 'active' | 'browser' | 'user' | 'system' | 'all'

const BROWSER_KEYWORDS = [
  'chrome',
  'brave',
  'firefox',
  'fennec',
  'edge',
  'opera',
  'kiwi',
  'duckduckgo',
  'sbrowser',
  'vivaldi',
  'yandex',
  'ucbrowser',
  'webview',
  'browser',
  'cromite',
  'torproject',
  'mises',
  'via.gp',
  'mark.via',
]

function isBrowserPackage(app: InstalledApp): boolean {
  const pkg = app.packageName.toLowerCase()
  const name = app.appName.toLowerCase()
  return BROWSER_KEYWORDS.some((kw) => pkg.includes(kw) || name.includes(kw))
}

const appsStore = useAppsStore()
const configStore = useConfigStore()
const ssaidStore = useSsaidStore()
const navStore = useNavigationStore()
const { appIcons, loadAppIcon, onIconError } = useAppIcons()

const searchQuery = ref('')
const activeFilter = ref<AppFilter>('user')
const renderLimit = ref(60)
const initializedFilter = ref(false)

const ssaidMap = computed(() => {
  const m = new Map<string, string>()
  for (const t of ssaidStore.targets) {
    m.set(t.package, t.ssaid)
  }
  return m
})

function hasDeviceOverride(pkg: string): boolean {
  return configStore.isPackageConfigured(pkg)
}

function hasSsaidOverride(pkg: string): boolean {
  return ssaidMap.value.has(pkg)
}

function hasCustomOverride(pkg: string): boolean {
  return hasDeviceOverride(pkg) || hasSsaidOverride(pkg)
}

const activeOverrideCount = computed(() => {
  const set = new Set<string>(configStore.configuredPackages)
  for (const t of ssaidStore.targets) set.add(t.package)
  return set.size
})

const globalLabel = computed(() => configStore.getGlobalDeviceSummary() || 'Main Profile')

const allMergedApps = computed<InstalledApp[]>(() => {
  const byPkg = new Map<string, InstalledApp>()
  for (const app of appsStore.installedApps) {
    byPkg.set(app.packageName, app)
  }
  const extraPkgs = new Set<string>([
    ...configStore.configuredPackages,
    ...ssaidStore.targets.map((t) => t.package),
  ])
  for (const pkg of extraPkgs) {
    if (!byPkg.has(pkg)) {
      const resolved = appsStore.resolvedPackageInfo[pkg]
      byPkg.set(pkg, {
        packageName: pkg,
        appName: resolved?.appName || pkg.split('.').pop() || pkg,
        isSystem: false,
      })
    }
  }
  return Array.from(byPkg.values()).sort((a, b) => {
    const aActive = hasCustomOverride(a.packageName) ? 0 : 1
    const bActive = hasCustomOverride(b.packageName) ? 0 : 1
    if (aActive !== bActive) return aActive - bActive
    return a.appName.localeCompare(b.appName)
  })
})

const browserCount = computed(
  () => allMergedApps.value.filter((app) => isBrowserPackage(app)).length
)

const displayedApps = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  return allMergedApps.value.filter((app) => {
    if (activeFilter.value === 'active' && !hasCustomOverride(app.packageName)) return false
    if (activeFilter.value === 'browser' && !isBrowserPackage(app)) return false
    if (activeFilter.value === 'user' && app.isSystem) return false
    if (activeFilter.value === 'system' && !app.isSystem) return false
    if (!q) return true
    return app.appName.toLowerCase().includes(q) || app.packageName.toLowerCase().includes(q)
  })
})

const visibleApps = computed(() => displayedApps.value.slice(0, renderLimit.value))

watch(
  visibleApps,
  (list) => {
    for (const app of list.slice(0, 30)) {
      if (!appIcons.value[app.packageName]) {
        void loadAppIcon(app.packageName)
      }
    }
  },
  { immediate: true }
)

watch([activeFilter, searchQuery], () => {
  renderLimit.value = 60
})

onMounted(async () => {
  await appsStore.ensureUserAppsLoaded()
  if (!initializedFilter.value) {
    initializedFilter.value = true
    activeFilter.value = activeOverrideCount.value > 0 ? 'active' : 'user'
  }
})

async function selectFilter(next: AppFilter) {
  activeFilter.value = next
  if (next === 'system' || next === 'all' || next === 'browser') {
    await appsStore.ensureSystemAppsLoaded()
  }
}

function appDeviceLabel(pkg: string): string {
  const tplName = configStore.getAppTemplate(pkg)
  if (tplName) return tplName
  const direct = configStore.getAppConfig(pkg)
  if (direct) return direct.model || direct.marketname || direct.brand || 'Custom Device'
  return ''
}

function hasBrowserShield(pkg: string): boolean {
  const direct = configStore.getAppConfig(pkg)
  if (direct?.browser_spoof) return true
  const tplName = configStore.getAppTemplate(pkg)
  if (tplName) {
    return Boolean(configStore.getTemplate(tplName)?.browser_spoof)
  }
  return false
}

function appDrmTag(pkg: string): string {
  const direct = configStore.getAppConfig(pkg)
  if (direct?.drm_security_level) return `DRM ${direct.drm_security_level}`
  const tplName = configStore.getAppTemplate(pkg)
  if (tplName) {
    const tpl = configStore.getTemplate(tplName)
    if (tpl?.drm_security_level) return `DRM ${tpl.drm_security_level}`
  }
  return ''
}

function appCarrierTag(pkg: string): string {
  const eff = configStore.getEffectiveDeviceForApp(pkg)
  if (eff.country && eff.carrier) return `${eff.country.toUpperCase()} • ${eff.carrier}`
  if (eff.carrier) return eff.carrier
  if (eff.country) return eff.country.toUpperCase()
  return ''
}

function inheritTextFor(pkg: string): string {
  if (configStore.isPackageExcludedFromGlobal(pkg)) {
    return 'Excluded from Global (Real hardware)'
  }
  if (configStore.isGlobalEnabled) {
    return `Using Global Persona (${globalLabel.value})`
  }
  return 'Using Original Hardware'
}

function fallbackIconFor(app: InstalledApp): string {
  const p = app.packageName.toLowerCase()
  if (p.includes('game') || p.includes('pubg') || p.includes('genshin') || p.includes('tencent')) {
    return 'sports_esports'
  }
  if (p.includes('photo') || p.includes('camera') || p.includes('gallery')) {
    return 'photo_library'
  }
  if (isBrowserPackage(app)) {
    return 'public'
  }
  if (p.includes('bank') || p.includes('pay') || p.includes('wallet')) {
    return 'account_balance'
  }
  return app.isSystem ? 'android' : 'apps'
}

function iconToneClass(app: InstalledApp): string {
  if (!hasCustomOverride(app.packageName)) return 'app-icon-box--muted'
  if (hasSsaidOverride(app.packageName) && !hasDeviceOverride(app.packageName)) {
    return 'app-icon-box--tertiary'
  }
  return app.isSystem ? 'app-icon-box--success' : 'app-icon-box--primary'
}

async function onToggleAppSwitch(app: InstalledApp, next: boolean) {
  const pkg = app.packageName
  try {
    if (!next) {
      await configStore.clearAppConfig(pkg)
      if (hasSsaidOverride(pkg)) {
        await ssaidStore.removeTarget(pkg)
      }
      showToast(`${app.appName} reset to default`)
      return
    }

    // Turning ON: assign existing saved template or flagship preset immediately
    const savedNames = Object.keys(configStore.getTemplates())
    const globalTpl = configStore.globalConfig?.template
    const pickName = savedNames.find((n) => n !== globalTpl) || savedNames[0] || ''

    if (pickName) {
      await configStore.assignAppToTemplate(pkg, pickName)
      showToast(`${app.appName} → ${pickName}`, 'success')
    } else {
      const flagship = OFFLINE_DEVICE_PRESETS[0]
      await configStore.setTemplate(flagship.displayName, presetToTemplate(flagship))
      await configStore.assignAppToTemplate(pkg, flagship.displayName)
      showToast(`${app.appName} → ${flagship.displayName}`, 'success')
    }
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to toggle app override', 'error')
  }
}
</script>

<style scoped>
.search-ico {
  color: var(--md-on-surface-variant);
  flex-shrink: 0;
}

.clear-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--md-on-surface-variant);
}

.apps-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.app-card {
  border-radius: 16px;
  background: var(--md-surface-container-low);
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  cursor: pointer;
  transition: background var(--dur-state) var(--ease-state);
}

.app-card:active {
  background: var(--md-surface-container);
}

.app-card-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.app-ident {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
  flex: 1;
}

.app-icon-box {
  width: 44px;
  height: 44px;
  border-radius: 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  flex-shrink: 0;
}

.app-icon-box--primary {
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
}

.app-icon-box--tertiary {
  background: var(--md-tertiary-container);
  color: var(--md-on-tertiary-container);
}

.app-icon-box--success {
  background: var(--md-success-container);
  color: var(--md-on-success-container);
}

.app-icon-box--muted {
  background: var(--md-surface-container-high);
  color: var(--md-on-surface-variant);
}

.app-icon-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.app-titles {
  min-width: 0;
  flex: 1;
}

.app-name {
  margin: 0;
  color: var(--md-on-surface);
}

.app-pkg {
  margin: 0;
  color: var(--md-on-surface-variant);
}

.app-card-strip {
  padding-top: 8px;
  border-top: 1px solid rgba(63, 72, 74, 0.3);
}

.app-card-strip--pills {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}

.app-card-strip--inherit {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.mode-pill {
  padding: 4px 10px;
  border-radius: 9999px;
}

.mode-pill--secondary {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
}

.mode-pill--primary {
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
}

.mode-pill--tertiary {
  background: var(--md-tertiary-container);
  color: var(--md-on-tertiary-container);
}

.mode-pill--surface {
  background: var(--md-surface-container-high);
  color: var(--md-on-surface-variant);
}

.inherit-text {
  color: var(--md-on-surface-variant);
}

.customize-link {
  color: var(--md-primary);
  flex-shrink: 0;
}

.apps-empty {
  padding: 44px 16px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  text-align: center;
  color: var(--md-on-surface-variant);
}

.apps-empty p {
  margin: 0;
  max-width: 280px;
}

.load-more-btn {
  align-self: center;
  margin-top: 4px;
}
</style>
