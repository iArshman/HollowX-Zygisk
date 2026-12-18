<template>
  <TopAppBar title="Apps" />

  <main class="st-main">
    <!-- Search Bar -->
    <div class="st-search-pill">
      <span class="material-symbols-outlined search-ico" style="font-size: 20px" aria-hidden="true">
        search
      </span>
      <input
        v-model="searchQuery"
        type="search"
        placeholder="Search apps or package name..."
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

    <!-- Filter Chips (includes Work & Clone profiles) -->
    <div class="st-chip-row" role="group" aria-label="Filter apps">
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
          style="font-size: 15px"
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
          style="font-size: 15px"
          aria-hidden="true"
        >
          check
        </span>
        <span>User</span>
      </button>

      <button
        type="button"
        class="st-chip"
        :class="{ 'is-active': activeFilter === 'work' }"
        :aria-pressed="activeFilter === 'work'"
        @click="selectFilter('work')"
      >
        <span
          v-if="activeFilter === 'work'"
          class="material-symbols-outlined"
          style="font-size: 15px"
          aria-hidden="true"
        >
          check
        </span>
        <span>Work ({{ workCount }})</span>
      </button>

      <button
        type="button"
        class="st-chip"
        :class="{ 'is-active': activeFilter === 'clone' }"
        :aria-pressed="activeFilter === 'clone'"
        @click="selectFilter('clone')"
      >
        <span
          v-if="activeFilter === 'clone'"
          class="material-symbols-outlined"
          style="font-size: 15px"
          aria-hidden="true"
        >
          check
        </span>
        <span>Clone ({{ cloneCount }})</span>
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
          style="font-size: 15px"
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
          style="font-size: 15px"
          aria-hidden="true"
        >
          check
        </span>
        <span>System</span>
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
          style="font-size: 15px"
          aria-hidden="true"
        >
          check
        </span>
        <span>All</span>
      </button>
    </div>

    <!-- Loading State -->
    <div v-if="appsStore.loading && displayedApps.length === 0" class="apps-empty m3-stagger">
      <M3LoadingIndicator :size="54" contained label="Loading installed apps" />
      <h2 class="t-title-md empty-title">Loading apps</h2>
      <p class="t-body-sm">Scanning installed packages and active overrides...</p>
    </div>

    <!-- Error State -->
    <div v-else-if="appsStore.error && displayedApps.length === 0" class="apps-empty m3-stagger">
      <M3ShapeBadge
        shape="sunny"
        :size="54"
        bg="var(--md-error-container)"
        fg="var(--md-on-error-container)"
      >
        <span
          class="material-symbols-outlined is-filled"
          style="font-size: 24px"
          aria-hidden="true"
        >
          error_outline
        </span>
      </M3ShapeBadge>
      <h2 class="t-title-md empty-title">Could not load installed apps</h2>
      <p class="t-body-sm">{{ appsStore.error }}</p>
      <button
        type="button"
        class="st-pill-btn st-pill-btn--tonal"
        @click="
          appsStore.loadInstalledApps({
            includeSystem: activeFilter === 'system' || activeFilter === 'all',
          })
        "
      >
        Retry
      </button>
    </div>

    <!-- Empty State -->
    <div v-else-if="displayedApps.length === 0" class="apps-empty m3-stagger">
      <M3ShapeBadge
        shape="cookie4"
        :size="54"
        bg="var(--md-primary-container)"
        fg="var(--md-on-primary-container)"
      >
        <span
          class="material-symbols-outlined is-filled"
          style="font-size: 24px"
          aria-hidden="true"
        >
          apps
        </span>
      </M3ShapeBadge>
      <h2 class="t-title-md empty-title">{{ emptyStateTitle }}</h2>
      <p class="t-body-sm">{{ emptyStateSub }}</p>
      <button
        v-if="activeFilter !== 'user'"
        type="button"
        class="st-pill-btn st-pill-btn--tonal"
        @click="selectFilter('user')"
      >
        Show User Apps
      </button>
    </div>

    <!-- App List -->
    <div v-else class="apps-wrap">
      <div class="m3-group">
        <div
          v-for="app in visibleApps"
          :key="app.packageName"
          role="button"
          tabindex="0"
          class="m3-group-item app-row"
          :class="{
            'is-overridden': hasOwnOverride(app.packageName),
            'is-inherited': isInheritedOnly(app.packageName),
          }"
          @click="navStore.openAppConfig(app)"
          @keydown.enter.prevent="navStore.openAppConfig(app)"
          @keydown.space.prevent="navStore.openAppConfig(app)"
        >
          <div class="app-row-top">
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
                  style="font-size: 20px"
                  aria-hidden="true"
                >
                  {{ fallbackIconFor(app) }}
                </span>
              </div>
              <div class="app-titles">
                <div class="app-name-line">
                  <h3 class="t-title-sm app-name truncate">{{ app.appName }}</h3>
                  <span
                    v-if="profileBadgeFor(app)"
                    class="user-badge t-label-md"
                    :class="`user-badge--${app.userProfileKind || 'other'}`"
                  >
                    {{ profileBadgeFor(app) }}
                  </span>
                </div>
                <p class="t-mono-sm app-pkg truncate">{{ app.packageName }}</p>
              </div>
            </div>

            <M3Switch
              size="md"
              :model-value="hasOwnOverride(app.packageName)"
              :aria-label="`Toggle ${app.appName} per-app spoof`"
              @click.stop
              @update:model-value="onToggleAppSwitch(app, $event)"
            />
          </div>

          <!-- Own Override Strip -->
          <div v-if="hasOwnOverride(app.packageName)" class="app-strip app-strip--pills">
            <span
              v-if="appDeviceLabel(app.packageName)"
              class="mode-pill mode-pill--primary t-label-md"
            >
              {{ appDeviceLabel(app.packageName) }}
            </span>
            <span
              v-if="hasSsaidOverride(app.packageName)"
              class="mode-pill mode-pill--tertiary t-label-md"
            >
              SSAID
            </span>
            <span
              v-if="appDrmTag(app.packageName)"
              class="mode-pill mode-pill--secondary t-label-md"
            >
              {{ appDrmTag(app.packageName) }}
            </span>
            <span
              v-if="hasBrowserShield(app.packageName)"
              class="mode-pill mode-pill--tertiary t-label-md"
            >
              Browser Spoof
            </span>
            <span
              v-if="appCarrierTag(app.packageName)"
              class="mode-pill mode-pill--surface t-label-md"
            >
              {{ appCarrierTag(app.packageName) }}
            </span>
          </div>

          <!-- Inherited from Personal (Work / Clone fallback) Strip -->
          <div v-else-if="isInheritedOnly(app.packageName)" class="app-strip app-strip--inherit">
            <span class="t-body-sm inherit-text truncate">
              Inherits Personal ({{ appDeviceLabel(app.packageName) || 'Spoofed' }})
            </span>
            <span class="t-label-md customize-link">Override</span>
          </div>

          <!-- Default / Global Strip -->
          <div v-else class="app-strip app-strip--inherit">
            <span class="t-body-sm inherit-text truncate">{{
              inheritTextFor(app.packageName)
            }}</span>
            <span class="t-label-md customize-link">Configure</span>
          </div>
        </div>
      </div>

      <button
        v-if="displayedApps.length > renderLimit"
        type="button"
        class="st-pill-btn st-pill-btn--surface st-pill-btn--lg load-more-btn"
        @click="renderLimit += 60"
      >
        Show More ({{ displayedApps.length - renderLimit }} remaining)
      </button>
    </div>

    <!-- Device Picker shown before enabling per-app spoof -->
    <DevicePickerSheet
      v-model="appPickerOpen"
      :title="pendingEnableApp ? `Spoof ${pendingEnableApp.appName} As` : 'Select Device'"
      @select="onAppDevicePicked"
    />
  </main>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import TopAppBar from '../components/m3/TopAppBar.vue'
import M3Switch from '../components/m3/M3Switch.vue'
import M3LoadingIndicator from '../components/m3/M3LoadingIndicator.vue'
import M3ShapeBadge from '../components/m3/M3ShapeBadge.vue'
import DevicePickerSheet, { type DevicePickResult } from '../components/m3/DevicePickerSheet.vue'
import { useAppsStore } from '../stores/apps'
import { useConfigStore } from '../stores/config'
import { useSsaidStore } from '../stores/ssaid'
import { useNavigationStore } from '../stores/navigation'
import { useAppIcons } from '../composables/useAppIcons'
import {
  classifyUserProfile,
  formatUserProfileLabel,
  packageDisplayName,
  packageInstanceKey,
  parsePackageUser,
} from '../utils/package'
import { showToast } from '../utils/toast'
import type { InstalledApp } from '../types'

type AppFilter = 'active' | 'user' | 'work' | 'clone' | 'browser' | 'system' | 'all'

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
const appPickerOpen = ref(false)
const pendingEnableApp = ref<InstalledApp | null>(null)

const ssaidMap = computed(() => {
  const m = new Map<string, string>()
  for (const t of ssaidStore.targets) {
    m.set(packageDisplayName(t.package), t.ssaid)
  }
  return m
})

function hasOwnDeviceOverride(pkg: string): boolean {
  return configStore.hasOwnPackageOverride(pkg)
}

function hasSsaidOverride(pkg: string): boolean {
  return ssaidMap.value.has(packageDisplayName(pkg))
}

function hasOwnOverride(pkg: string): boolean {
  return hasOwnDeviceOverride(pkg) || hasSsaidOverride(pkg)
}

function isInheritedOnly(pkg: string): boolean {
  return !hasOwnOverride(pkg) && configStore.isPackageOverrideInherited(pkg)
}

function getProfileKind(app: InstalledApp) {
  if (app.userProfileKind) return app.userProfileKind
  const { userId } = parsePackageUser(app.packageName)
  return classifyUserProfile(userId)
}

function profileBadgeFor(app: InstalledApp): string {
  const kind = getProfileKind(app)
  if (kind === 'personal') return ''
  if (app.userProfileLabel) return app.userProfileLabel
  const { userId } = parsePackageUser(app.packageName)
  return formatUserProfileLabel(kind, userId)
}

const activeOverrideCount = computed(() => {
  const set = new Set<string>()
  for (const pkg of configStore.configuredPackages) set.add(packageInstanceKey(pkg))
  for (const t of ssaidStore.targets) set.add(packageInstanceKey(t.package))
  return set.size
})

const globalLabel = computed(() => configStore.getGlobalDeviceSummary() || 'Global Spoof')

const allMergedApps = computed<InstalledApp[]>(() => {
  const byInstance = new Map<string, InstalledApp>()
  for (const app of appsStore.installedApps) {
    const key = packageInstanceKey(app.packageName)
    byInstance.set(key, app)
  }
  const extraPkgs = new Set<string>([
    ...configStore.configuredPackages,
    ...ssaidStore.targets.map((t) => t.package),
  ])
  for (const rawPkg of extraPkgs) {
    const displayPkg = packageDisplayName(rawPkg)
    const key = packageInstanceKey(displayPkg)
    if (!byInstance.has(key)) {
      const resolved = appsStore.resolvedPackageInfo[displayPkg]
      const { base, userId } = parsePackageUser(displayPkg)
      const kind = resolved?.userProfileKind ?? classifyUserProfile(userId)
      byInstance.set(key, {
        packageName: displayPkg,
        appName: resolved?.appName || base.split('.').pop() || base,
        isSystem: false,
        userId,
        userProfileKind: kind,
        userProfileLabel: resolved?.userProfileLabel ?? formatUserProfileLabel(kind, userId),
      })
    }
  }
  return Array.from(byInstance.values()).sort((a, b) => {
    const aRank = hasOwnOverride(a.packageName) ? 0 : isInheritedOnly(a.packageName) ? 1 : 2
    const bRank = hasOwnOverride(b.packageName) ? 0 : isInheritedOnly(b.packageName) ? 1 : 2
    if (aRank !== bRank) return aRank - bRank
    const nameCmp = a.appName.localeCompare(b.appName)
    if (nameCmp !== 0) return nameCmp
    return (a.userId ?? 0) - (b.userId ?? 0)
  })
})

const workCount = computed(
  () => allMergedApps.value.filter((app) => getProfileKind(app) === 'work').length
)

const cloneCount = computed(
  () => allMergedApps.value.filter((app) => getProfileKind(app) === 'clone').length
)

const browserCount = computed(
  () => allMergedApps.value.filter((app) => isBrowserPackage(app)).length
)

const displayedApps = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  return allMergedApps.value.filter((app) => {
    const kind = getProfileKind(app)
    if (activeFilter.value === 'active' && !hasOwnOverride(app.packageName)) return false
    if (activeFilter.value === 'work' && kind !== 'work') return false
    if (activeFilter.value === 'clone' && kind !== 'clone') return false
    if (activeFilter.value === 'browser' && !isBrowserPackage(app)) return false
    if (activeFilter.value === 'user' && app.isSystem) return false
    if (activeFilter.value === 'system' && !app.isSystem) return false
    if (!q) return true
    return (
      app.appName.toLowerCase().includes(q) ||
      app.packageName.toLowerCase().includes(q) ||
      profileBadgeFor(app).toLowerCase().includes(q)
    )
  })
})

const visibleApps = computed(() => displayedApps.value.slice(0, renderLimit.value))

const emptyStateTitle = computed(() => {
  if (activeFilter.value === 'active') return 'No active per-app overrides'
  if (activeFilter.value === 'work') return 'No Work Profile apps found'
  if (activeFilter.value === 'clone') return 'No Cloned / Dual apps found'
  return 'No matching apps'
})

const emptyStateSub = computed(() => {
  if (activeFilter.value === 'active') {
    return 'Toggle any app in User, Work, or Clone to pick a target device profile.'
  }
  if (activeFilter.value === 'work') {
    return 'Android Work Profile apps (e.g. Island, Shelter, managed profiles) appear here.'
  }
  if (activeFilter.value === 'clone') {
    return 'Dual Apps / Cloned apps (user 999 / 95) appear here when installed.'
  }
  return 'Try a different search query or filter.'
})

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

watch(appPickerOpen, (open) => {
  if (!open) {
    pendingEnableApp.value = null
  }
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
  if (tplName) {
    const tpl = configStore.getTemplate(tplName)
    return tpl?.marketname || tpl?.model || tplName
  }
  const direct = configStore.getAppConfig(pkg)
  if (direct) return direct.marketname || direct.model || direct.brand || 'Custom Device'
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
  if (direct?.drm_security_level) {
    return `Widevine ${String(direct.drm_security_level).toUpperCase()}`
  }
  const tplName = configStore.getAppTemplate(pkg)
  if (tplName) {
    const tpl = configStore.getTemplate(tplName)
    if (tpl?.drm_security_level) {
      return `Widevine ${String(tpl.drm_security_level).toUpperCase()}`
    }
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
    return 'Stock device (excluded from Global)'
  }
  if (configStore.isGlobalEnabled) {
    return `Global Spoof (${globalLabel.value})`
  }
  return 'Stock device'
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
  if (!hasOwnOverride(app.packageName)) return 'app-icon-box--muted'
  if (hasSsaidOverride(app.packageName) && !hasOwnDeviceOverride(app.packageName)) {
    return 'app-icon-box--tertiary'
  }
  return app.isSystem ? 'app-icon-box--success' : 'app-icon-box--primary'
}

/** Turning an app switch ON always opens the Device Picker first so user chooses the target device. */
async function onToggleAppSwitch(app: InstalledApp, next: boolean) {
  const pkg = app.packageName
  if (next) {
    pendingEnableApp.value = app
    appPickerOpen.value = true
    return
  }

  try {
    await configStore.clearAppConfig(pkg)
    if (hasSsaidOverride(pkg)) {
      await ssaidStore.removeTarget(pkg)
    }
    showToast(`${app.appName} reset to default`)
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to clear app override', 'error')
  }
}

async function onAppDevicePicked(result: DevicePickResult) {
  const target = pendingEnableApp.value
  pendingEnableApp.value = null
  if (!target) return

  const pkg = target.packageName
  try {
    const existing = configStore.getTemplates()
    if (result.source === 'saved' && existing[result.name]) {
      await configStore.assignAppToTemplate(pkg, result.name)
    } else {
      const {
        packages: _p,
        ssaid_targets: _st,
        version: _v,
        version_code: _vc,
        author: _a,
        description: _d,
        ...fields
      } = result.template
      await configStore.setAppConfig({
        package: pkg,
        ...fields,
      })
    }
    const label = result.template.marketname || result.template.model || result.name
    showToast(`${target.appName} → ${label}`, 'success')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to apply per-app spoof', 'error')
  }
}
</script>

<style scoped>
.search-ico {
  color: var(--md-on-surface-variant);
  flex-shrink: 0;
}

.clear-btn {
  width: 36px;
  height: 36px;
  border-radius: var(--md-shape-full);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--md-on-surface-variant);
}

.apps-wrap {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.st-chip.is-active .material-symbols-outlined {
  animation: m3-pop-in var(--dur-spring-fast) var(--ease-spring-fast) both;
}

.app-row {
  padding: 12px 14px;
  display: flex;
  flex-direction: column;
  gap: 9px;
  cursor: pointer;
}

.app-row:hover {
  background: var(--surface-card-hover);
}

.app-row:active {
  background: var(--md-surface-container-high);
}

.app-row.is-overridden {
  background: var(--surface-card-hover);
  box-shadow:
    inset 3px 0 0 var(--md-primary),
    var(--surface-card-shadow);
}

.app-row.is-inherited {
  box-shadow:
    inset 3px 0 0 var(--md-outline),
    var(--surface-card-shadow);
}

.app-row-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.app-ident {
  display: flex;
  align-items: center;
  gap: 11px;
  min-width: 0;
  flex: 1;
}

.app-icon-box {
  width: 40px;
  height: 40px;
  border-radius: 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  flex-shrink: 0;
  transition:
    border-radius var(--dur-spring) var(--ease-spring),
    transform var(--dur-spring) var(--ease-spring);
}

.app-row.is-overridden .app-icon-box {
  border-radius: 18px 18px 18px 6px;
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

.app-name-line {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}

.app-name {
  margin: 0;
  color: var(--md-on-surface);
}

.user-badge {
  padding: 1px 7px;
  border-radius: var(--md-shape-full);
  font-size: 10.5px;
  line-height: 15px;
  flex-shrink: 0;
}

.user-badge--work {
  background: var(--md-warning-container);
  color: var(--md-on-warning-container);
}

.user-badge--clone {
  background: var(--md-tertiary-container);
  color: var(--md-on-tertiary-container);
}

.user-badge--other {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
}

.app-pkg {
  margin: 1px 0 0;
  color: var(--md-on-surface-variant);
}

.app-strip {
  padding-top: 8px;
  border-top: 1px solid var(--md-outline-subtle);
}

.app-strip--pills {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}

.app-strip--inherit {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.mode-pill {
  padding: 3px 9px;
  border-radius: var(--md-shape-full);
}

.mode-pill--primary {
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
}

.mode-pill--secondary {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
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
  padding: 36px 20px;
  border-radius: var(--md-shape-lg);
  background: var(--surface-card);
  border: 1px solid var(--surface-card-border);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  text-align: center;
  color: var(--md-on-surface-variant);
}

.empty-title {
  margin: 2px 0 0;
  color: var(--md-on-surface);
}

.apps-empty p {
  margin: 0;
  max-width: 280px;
}

.load-more-btn {
  width: 100%;
}
</style>
