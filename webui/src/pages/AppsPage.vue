<template>
  <div class="hx-page">
    <header class="hx-top-bar">
      <h1 class="hx-page-title">{{ t('apps.title') }}</h1>
      <span class="apps-count tabular">
        {{
          configStore.isGlobalEnabled
            ? `Global · ${configStore.configuredAppCount} custom`
            : `${configStore.configuredAppCount} active`
        }}
      </span>
    </header>

    <!-- M3 Pill Search Bar -->
    <div class="hx-search-bar">
      <Search :size="18" />
      <input
        v-model="searchQuery"
        type="search"
        :placeholder="t('apps.search_placeholder')"
        autocomplete="off"
        spellcheck="false"
      />
      <button v-if="searchQuery" type="button" class="hx-icon-btn" @click="searchQuery = ''">
        <X :size="16" />
      </button>
    </div>

    <!-- Clean Single-Line Filter Chips -->
    <div class="hx-chip-row">
      <button
        type="button"
        class="hx-chip"
        :class="{ 'hx-chip--active': filter === 'all' }"
        @click="filter = 'all'"
      >
        {{ t('apps.filter.all') }}
      </button>
      <button
        type="button"
        class="hx-chip"
        :class="{ 'hx-chip--active': filter === 'spoofed' }"
        @click="filter = 'spoofed'"
      >
        {{ t('apps.filter.spoofed') }}
      </button>
      <button
        type="button"
        class="hx-chip"
        :class="{ 'hx-chip--active': filter === 'custom' }"
        @click="filter = 'custom'"
      >
        {{ t('apps.filter.custom') }} ({{ configStore.configuredAppCount }})
      </button>
      <button
        v-if="configStore.isGlobalEnabled"
        type="button"
        class="hx-chip"
        :class="{ 'hx-chip--active': filter === 'excluded' }"
        @click="filter = 'excluded'"
      >
        {{ t('apps.filter.excluded') }}
      </button>
      <button
        type="button"
        class="hx-chip"
        :class="{ 'hx-chip--active': showSystem }"
        @click="toggleSystemApps"
      >
        {{ t('apps.filter.system') }}
      </button>
    </div>

    <!-- Loading Skeleton -->
    <div v-if="appsStore.loading && visibleApps.length === 0" class="hx-group">
      <div v-for="n in 8" :key="n" class="hx-row">
        <div class="skel-icon" />
        <div class="hx-row-body">
          <div class="skel-line skel-line--title" />
          <div class="skel-line skel-line--sub" />
        </div>
      </div>
    </div>

    <!-- Empty State -->
    <div v-else-if="visibleApps.length === 0" class="empty-state">
      <Smartphone :size="28" />
      <p>{{ t('apps.empty') }}</p>
    </div>

    <!-- Native Grouped Android App List -->
    <div v-else class="hx-group">
      <div
        v-for="item in visibleApps"
        :key="item.app.packageName"
        class="hx-row hx-row--clickable"
        @click="openEditor(item.app)"
      >
        <div class="app-icon-box">
          <img
            v-if="iconSrc(item.app.packageName)"
            :src="iconSrc(item.app.packageName)"
            alt=""
            loading="lazy"
            class="app-icon-img"
            @error="onIconError(item.app.packageName)"
          />
          <Smartphone v-else :size="22" class="app-icon-fallback" />
        </div>

        <div class="hx-row-body">
          <span class="hx-row-title">{{ item.app.appName }}</span>
          <span
            class="hx-row-sub"
            :class="{
              'sub-active': item.eff.mode === 'custom' || item.eff.mode === 'template',
              'sub-global': item.eff.mode === 'global',
              mono: item.eff.mode === 'off',
            }"
          >
            {{ item.subtitle }}
          </span>
        </div>

        <M3Switch
          :model-value="item.switchOn"
          :aria-label="`Toggle spoof for ${item.app.appName}`"
          @change="(val: boolean) => handleQuickSwitch(item.app, item.eff.mode, val)"
        />
      </div>
    </div>

    <!-- Unified Per-App Sheet (Device + Carrier/Region + SSAID + Advanced) -->
    <AppProfileSheet
      v-model="sheetOpen"
      :package-name="selectedApp?.packageName || ''"
      :app="selectedApp"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Search, Smartphone, X } from '@lucide/vue'
import M3Switch from '../components/m3/M3Switch.vue'
import AppProfileSheet from '../components/sheets/AppProfileSheet.vue'
import { useAppsStore } from '../stores/apps'
import { useConfigStore } from '../stores/config'
import { useSsaidStore } from '../stores/ssaid'
import { useSettingsStore } from '../stores/settings'
import { useNavigationStore } from '../stores/navigation'
import { useAppIcons } from '../composables/useAppIcons'
import { showToast } from '../utils/toast'
import { useI18n } from '../utils/i18n'
import type { InstalledApp } from '../types'

const { t } = useI18n()
const appsStore = useAppsStore()
const configStore = useConfigStore()
const ssaidStore = useSsaidStore()
const settingsStore = useSettingsStore()
const navStore = useNavigationStore()

const searchQuery = ref('')
const filter = ref<'all' | 'spoofed' | 'custom' | 'excluded'>('all')
const showSystem = ref(settingsStore.showSystemApps)

const sheetOpen = ref(false)
const selectedApp = ref<InstalledApp | null>(null)

const { appIcons, onIconError, loadAppIcon } = useAppIcons()

function iconSrc(pkg: string): string {
  const val = appIcons.value[pkg]
  return val && val !== 'fallback' ? val : ''
}

const ssaidSet = computed(() => new Set(ssaidStore.targets.map((item) => item.package)))

const enrichedApps = computed(() => {
  const list = appsStore.installedApps.filter((a) => showSystem.value || !a.isSystem)
  return list.map((app) => {
    const eff = configStore.getEffectiveDeviceForApp(app.packageName)
    const bare = app.packageName.split('@')[0]
    const hasSsaid = ssaidSet.value.has(bare)

    let subtitle = app.packageName
    if (eff.mode === 'custom' || eff.mode === 'template') {
      const parts = [eff.label]
      if (eff.country) parts.push(eff.country)
      if (hasSsaid) parts.push('SSAID')
      subtitle = parts.join(' · ')
    } else if (eff.mode === 'global') {
      const parts = [`Global · ${eff.label}`]
      if (hasSsaid) parts.push('SSAID')
      subtitle = parts.join(' · ')
    } else if (eff.mode === 'excluded') {
      subtitle = hasSsaid ? 'Excluded from Global · SSAID' : t('apps.status.excluded')
    } else if (hasSsaid) {
      subtitle = `Android ID spoofed · ${app.packageName}`
    }

    const switchOn = eff.mode === 'custom' || eff.mode === 'template' || eff.mode === 'global'

    return { app, eff, hasSsaid, subtitle, switchOn }
  })
})

const visibleApps = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  return enrichedApps.value
    .filter((item) => {
      if (filter.value === 'spoofed' && !item.switchOn && !item.hasSsaid) return false
      if (filter.value === 'custom' && item.eff.mode !== 'custom' && item.eff.mode !== 'template') {
        return false
      }
      if (filter.value === 'excluded' && item.eff.mode !== 'excluded') return false
      if (!q) return true
      return (
        item.app.appName.toLowerCase().includes(q) ||
        item.app.packageName.toLowerCase().includes(q) ||
        item.eff.label.toLowerCase().includes(q)
      )
    })
    .sort((a, b) => {
      // Custom overrides first, then alphabetical
      const rank = (m: string) =>
        m === 'custom' || m === 'template' ? 0 : m === 'excluded' ? 2 : 1
      const diff = rank(a.eff.mode) - rank(b.eff.mode)
      if (diff !== 0) return diff
      return a.app.appName.localeCompare(b.app.appName)
    })
})

watch(
  visibleApps,
  (items) => {
    for (const item of items.slice(0, 40)) {
      loadAppIcon(item.app.packageName)
    }
  },
  { immediate: true }
)

async function ensureAppsLoaded() {
  await appsStore.loadInstalledApps({
    includeSystem: showSystem.value,
    resolvePackages: configStore.configuredPackages,
  })
}

async function toggleSystemApps() {
  showSystem.value = !showSystem.value
  settingsStore.setShowSystemApps(showSystem.value)
  await ensureAppsLoaded()
}

function openEditor(app: InstalledApp) {
  selectedApp.value = app
  sheetOpen.value = true
}

async function handleQuickSwitch(
  app: InstalledApp,
  currentMode: 'custom' | 'template' | 'global' | 'excluded' | 'off',
  nextOn: boolean
) {
  if (configStore.isGlobalEnabled) {
    if (!nextOn) {
      // Turn off spoofing for this app -> clear any custom override + exclude from Global
      await configStore.clearAppConfig(app.packageName)
      await configStore.setPackageGlobalExclusion(app.packageName, true)
      showToast(`${app.appName} excluded from Global`)
    } else {
      // Re-enable Global for this app
      await configStore.setPackageGlobalExclusion(app.packageName, false)
      showToast(`${app.appName} using Global profile`)
    }
    return
  }

  // Per-App Only Mode
  if (nextOn) {
    openEditor(app)
  } else if (currentMode === 'custom' || currentMode === 'template') {
    await configStore.clearAppConfig(app.packageName)
    showToast(`Spoofing disabled for ${app.appName}`)
  }
}

watch(
  () => navStore.editingPackage,
  (pkg) => {
    if (!pkg) return
    const consumed = navStore.consumeEditingPackage()
    if (!consumed) return
    const existing = appsStore.installedApps.find((a) => a.packageName === consumed)
    selectedApp.value = existing || {
      packageName: consumed,
      appName: consumed.split('@')[0],
    }
    sheetOpen.value = true
  },
  { immediate: true }
)

onMounted(() => {
  ensureAppsLoaded()
  if (!ssaidStore.loaded) {
    ssaidStore.refresh().catch(() => {})
  }
})
</script>

<style scoped>
.apps-count {
  font-size: 13px;
  font-weight: 600;
  color: var(--md-on-surface-muted);
}

.app-icon-box {
  width: 44px;
  height: 44px;
  border-radius: 12px;
  overflow: hidden;
  background: var(--md-surface-container-high);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.app-icon-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.app-icon-fallback {
  color: var(--md-on-surface-muted);
}

.sub-active {
  color: var(--md-primary);
  font-weight: 500;
}

.sub-global {
  color: var(--md-on-surface-variant);
}

.empty-state {
  padding: 56px 24px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  color: var(--md-on-surface-muted);
  text-align: center;
}

.empty-state p {
  margin: 0;
  font-size: 14px;
}

.skel-icon {
  width: 44px;
  height: 44px;
  border-radius: 12px;
  background: var(--md-surface-container-high);
  flex-shrink: 0;
}

.skel-line {
  height: 12px;
  border-radius: 6px;
  background: var(--md-surface-container-high);
}

.skel-line--title {
  width: 46%;
}

.skel-line--sub {
  width: 68%;
  margin-top: 6px;
}
</style>
