<template>
  <TopAppBar />

  <main class="st-main">
    <!-- 1. Pure Material 3 Expressive Main Profile Hero Card -->
    <article class="hero-card">
      <div class="hero-top">
        <span class="status-pill t-label-md" :class="heroStatusClass">
          <span class="status-dot" aria-hidden="true" />
          <span>{{ heroStatusText }}</span>
        </span>

        <M3Switch
          size="lg"
          :model-value="configStore.isGlobalEnabled"
          aria-label="Toggle main profile spoofing"
          @update:model-value="onToggleGlobal"
        />
      </div>

      <div class="hero-focal">
        <div class="hero-phone-box">
          <span
            class="material-symbols-outlined is-filled"
            style="font-size: 34px"
            aria-hidden="true"
          >
            smartphone
          </span>
        </div>
        <div class="hero-focal-text">
          <span class="t-label-md hero-kicker">Main Profile</span>
          <h2 class="t-display hero-title truncate">{{ heroDeviceName }}</h2>
          <p class="t-body-sm hero-sub truncate">{{ heroDeviceSubtitle }}</p>
        </div>
      </div>

      <div class="hero-actions">
        <button type="button" class="hero-apps-pill" @click="navStore.navigateTo('apps')">
          <span
            class="material-symbols-outlined hero-apps-ico"
            style="font-size: 18px"
            aria-hidden="true"
          >
            apps
          </span>
          <span class="t-label-md hero-apps-text truncate">{{ heroAppsSummary }}</span>
        </button>

        <button
          type="button"
          class="st-pill-btn st-pill-btn--primary hero-switch-btn"
          @click="navStore.requestGlobalSheet()"
        >
          <span class="material-symbols-outlined" style="font-size: 18px" aria-hidden="true">
            swap_horiz
          </span>
          <span>Switch</span>
        </button>
      </div>
    </article>

    <!-- 2. Expressive Bento Stat Tiles (Custom Apps + Unique IDs) -->
    <div class="bento-grid">
      <button
        type="button"
        class="bento-card bento-card--secondary"
        @click="navStore.navigateTo('apps')"
      >
        <div class="bento-head">
          <span class="material-symbols-outlined" style="font-size: 22px" aria-hidden="true">
            apps
          </span>
          <span class="bento-badge t-label-md">Per-App</span>
        </div>
        <div class="bento-body">
          <div class="t-display bento-num tabular">{{ customAppsCount }}</div>
          <div class="t-title-sm bento-title">Custom Apps</div>
          <div class="t-body-sm bento-sub truncate">{{ customAppsPreview }}</div>
        </div>
      </button>

      <button
        type="button"
        class="bento-card bento-card--tertiary"
        @click="navStore.navigateTo('apps')"
      >
        <div class="bento-head">
          <span class="material-symbols-outlined" style="font-size: 22px" aria-hidden="true">
            fingerprint
          </span>
          <span class="bento-badge t-label-md">App ID</span>
        </div>
        <div class="bento-body">
          <div class="t-display bento-num tabular">{{ ssaidStore.targetCount }}</div>
          <div class="t-title-sm bento-title">Unique IDs</div>
          <div class="t-body-sm bento-sub truncate">Random ID per app</div>
        </div>
      </button>
    </div>

    <!-- 3. Android Quick Settings Style Health & Logs Pill -->
    <button type="button" class="health-tile" @click="navStore.requestHealthSheet()">
      <div class="health-left">
        <span
          class="material-symbols-outlined health-ico"
          :class="{ 'is-warn': hasHealthWarning }"
          style="font-size: 20px"
          aria-hidden="true"
        >
          {{ hasHealthWarning ? 'warning' : 'troubleshoot' }}
        </span>
        <div class="health-text">
          <div class="t-title-sm health-title truncate">Health &amp; Logs</div>
          <div class="t-body-sm health-sub truncate">{{ healthSubtitle }}</div>
        </div>
      </div>
      <span
        class="material-symbols-outlined health-chevron"
        style="font-size: 20px"
        aria-hidden="true"
      >
        chevron_right
      </span>
    </button>

    <!-- 4. Friendly Live Identity Readout with Spoofed vs Original Toggle -->
    <article class="identity-card">
      <header class="identity-header">
        <div class="identity-titles">
          <h3 class="t-title-md identity-heading">Device Identity</h3>
          <p class="t-body-sm identity-sub">
            {{
              identityView === 'spoofed'
                ? 'Showing active spoofed values'
                : 'Showing original hardware backup'
            }}
          </p>
        </div>

        <div class="id-toggle" role="group" aria-label="Identity view mode">
          <button
            type="button"
            class="id-toggle-btn t-label-md"
            :class="{ 'is-active': identityView === 'spoofed' }"
            @click="identityView = 'spoofed'"
          >
            Spoofed
          </button>
          <button
            type="button"
            class="id-toggle-btn t-label-md"
            :class="{ 'is-active': identityView === 'original' }"
            @click="identityView = 'original'"
          >
            Original
          </button>
        </div>
      </header>

      <!-- Spoofed View -->
      <div v-if="identityView === 'spoofed'" class="prop-grid">
        <div class="prop-cell">
          <div class="t-body-sm prop-label">Model</div>
          <div class="t-mono-md prop-val prop-val--primary truncate">{{ spoofedModel }}</div>
        </div>
        <div class="prop-cell">
          <div class="t-body-sm prop-label">Brand &amp; Patch</div>
          <div class="t-mono-md prop-val truncate">{{ spoofedBrandPatch }}</div>
        </div>
        <div class="prop-cell prop-cell--full">
          <div class="t-body-sm prop-label">Build Fingerprint</div>
          <div class="t-mono-md prop-val prop-val--primary break-all">{{ spoofedFingerprint }}</div>
        </div>
      </div>

      <!-- Original Hardware View -->
      <div v-else class="prop-grid">
        <div class="prop-cell">
          <div class="t-body-sm prop-label">Real Model</div>
          <div class="t-mono-md prop-val prop-val--tertiary truncate">{{ realHardware.model }}</div>
        </div>
        <div class="prop-cell">
          <div class="t-body-sm prop-label">Real Android ID</div>
          <div class="t-mono-md prop-val truncate">{{ realHardware.androidId }}</div>
        </div>
        <div class="prop-cell prop-cell--full">
          <div class="t-body-sm prop-label">Original Fingerprint</div>
          <div class="t-mono-md prop-val prop-val--muted break-all">
            {{ realHardware.fingerprint }}
          </div>
        </div>
      </div>
    </article>
  </main>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import TopAppBar from '../components/m3/TopAppBar.vue'
import M3Switch from '../components/m3/M3Switch.vue'
import { useConfigStore } from '../stores/config'
import { useAppsStore } from '../stores/apps'
import { useSsaidStore } from '../stores/ssaid'
import { useNavigationStore } from '../stores/navigation'
import { evaluateDeviceSafety } from '../utils/propSafety'
import { readRealHardwareInfo, type RealHardwareInfo } from '../utils/hardwareProps'
import { OFFLINE_DEVICE_PRESETS, presetToTemplate } from '../utils/offlinePresets'
import { showToast } from '../utils/toast'

const configStore = useConfigStore()
const appsStore = useAppsStore()
const ssaidStore = useSsaidStore()
const navStore = useNavigationStore()

const identityView = ref<'spoofed' | 'original'>('spoofed')
const realHardware = ref<RealHardwareInfo>({
  model: 'Loading...',
  brand: '—',
  device: '—',
  androidVersion: '?',
  securityPatch: '—',
  fingerprint: 'Reading system properties...',
  androidId: '—',
})

onMounted(async () => {
  realHardware.value = await readRealHardwareInfo()
})

const globalSummary = computed(() => configStore.getGlobalDeviceSummary())

const effectiveGlobalProps = computed(() => {
  const g = configStore.globalConfig
  if (!g) return null
  if (g.template) {
    const tpl = configStore.getTemplate(g.template)
    if (tpl) return { ...tpl, ...g }
  }
  return g
})

const customAppsCount = computed(() => {
  const pkgSet = new Set<string>(configStore.configuredPackages)
  for (const t of ssaidStore.targets) {
    pkgSet.add(t.package)
  }
  return pkgSet.size
})

const customAppsPreview = computed(() => {
  const pkgSet = new Set<string>(configStore.configuredPackages)
  for (const t of ssaidStore.targets) pkgSet.add(t.package)
  const pkgs = Array.from(pkgSet)
  if (pkgs.length === 0) return 'Tap to customize apps'
  const names = pkgs.slice(0, 3).map((pkg) => {
    const match = appsStore.installedApps.find((a) => a.packageName === pkg)
    if (match?.appName) return match.appName
    const tail = pkg.split('.').pop() || pkg
    return tail.charAt(0).toUpperCase() + tail.slice(1)
  })
  return names.join(', ')
})

const heroStatusText = computed(() => {
  if (ssaidStore.safeMode) return 'Safe Mode • Paused'
  if (configStore.isGlobalEnabled) return 'Active • Zygisk'
  if (customAppsCount.value > 0) return 'Per-App Only • Zygisk'
  return 'Paused • Zygisk'
})

const heroStatusClass = computed(() => {
  if (ssaidStore.safeMode) return 'status-pill--warn'
  if (configStore.isGlobalEnabled || customAppsCount.value > 0) return 'status-pill--success'
  return 'status-pill--muted'
})

const heroDeviceName = computed(() => {
  if (!configStore.isGlobalEnabled) {
    return customAppsCount.value > 0 ? 'Per-App Mode' : 'Global Off'
  }
  return globalSummary.value || 'Not Selected'
})

function formatPatchShort(patch?: string): string {
  if (!patch) return ''
  const parts = patch.split('-')
  if (parts.length < 2) return patch
  const months = [
    'Jan',
    'Feb',
    'Mar',
    'Apr',
    'May',
    'Jun',
    'Jul',
    'Aug',
    'Sep',
    'Oct',
    'Nov',
    'Dec',
  ]
  const m = parseInt(parts[1], 10)
  if (m >= 1 && m <= 12) return `${months[m - 1]} ${parts[0]}`
  return patch
}

const heroDeviceSubtitle = computed(() => {
  if (!configStore.isGlobalEnabled) {
    return customAppsCount.value > 0
      ? `${customAppsCount.value} app override(s) active • System untouched`
      : 'Toggle on or customize individual apps'
  }
  const p = effectiveGlobalProps.value
  const parts = [
    p?.android_version ? `Android ${p.android_version}` : '',
    p?.device || p?.model || '',
    formatPatchShort(p?.security_patch) || (p?.brand ? p.brand : ''),
  ].filter(Boolean)
  return parts.length > 0 ? parts.join(' • ') : 'Tap Switch to choose a phone profile'
})

const heroAppsSummary = computed(() => {
  const total = appsStore.installedApps.length
  const custom = customAppsCount.value
  if (total > 0) {
    return `${total} apps • ${custom} active`
  }
  return `${custom} custom app${custom === 1 ? '' : 's'}`
})

const totalAuditIssues = computed(() => {
  let count = 0
  if (effectiveGlobalProps.value && configStore.isGlobalEnabled) {
    count += evaluateDeviceSafety(effectiveGlobalProps.value).findings.length
  }
  for (const app of configStore.getApps()) {
    count += evaluateDeviceSafety(app).findings.length
  }
  for (const tpl of Object.values(configStore.getTemplates())) {
    count += evaluateDeviceSafety(tpl).findings.length
  }
  return count
})

const hasHealthWarning = computed(() => ssaidStore.safeMode || totalAuditIssues.value > 0)

const healthSubtitle = computed(() => {
  if (ssaidStore.safeMode) return 'Boot-Guard Safe Mode triggered • Tap to resume'
  if (totalAuditIssues.value > 0) {
    return `${totalAuditIssues.value} prop safety notice${totalAuditIssues.value === 1 ? '' : 's'} • Tap to inspect`
  }
  if (ssaidStore.pendingReboot) return 'Reboot recommended to apply Android ID changes'
  return 'All hooks OK • Zygisk running'
})

const spoofedModel = computed(() => {
  if (!configStore.isGlobalEnabled) return 'Not spoofed globally'
  return effectiveGlobalProps.value?.model || globalSummary.value || '—'
})

const spoofedBrandPatch = computed(() => {
  if (!configStore.isGlobalEnabled) return 'Per-app only'
  const p = effectiveGlobalProps.value
  const parts = [
    p?.brand || p?.manufacturer || '',
    formatPatchShort(p?.security_patch) || '',
  ].filter(Boolean)
  return parts.join(' • ') || '—'
})

const spoofedFingerprint = computed(() => {
  if (!configStore.isGlobalEnabled) {
    return customAppsCount.value > 0
      ? 'Global spoofing is off — only selected apps receive custom fingerprints.'
      : 'Global spoofing is off — device reports original hardware fingerprint.'
  }
  return effectiveGlobalProps.value?.fingerprint || 'Inherited from system / template'
})

async function onToggleGlobal(next: boolean) {
  try {
    if (next && !configStore.getGlobalDeviceSummary()) {
      const savedNames = Object.keys(configStore.getTemplates())
      if (savedNames.length > 0) {
        await configStore.setGlobalFromTemplate(savedNames[0])
      } else {
        const flagship = OFFLINE_DEVICE_PRESETS[0]
        await configStore.setTemplate(flagship.displayName, presetToTemplate(flagship))
        await configStore.setGlobalFromTemplate(flagship.displayName)
      }
      showToast('Main Profile activated', 'success')
      return
    }
    await configStore.setGlobalEnabled(next)
    showToast(next ? 'Global spoofing enabled' : 'Global spoofing paused (Per-App still active)')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to update global state', 'error')
  }
}
</script>

<style scoped>
/* 1. Hero Card */
.hero-card {
  border-radius: 24px;
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.hero-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.status-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 14px;
  border-radius: 9999px;
}

.status-pill--success {
  background: var(--md-success-container);
  color: var(--md-on-success-container);
}

.status-pill--warn {
  background: var(--md-warning-container);
  color: var(--md-on-warning-container);
}

.status-pill--muted {
  background: var(--md-scrim-soft);
  color: var(--md-on-primary-container);
}

.status-dot {
  width: 8px;
  height: 8px;
  border-radius: 9999px;
  background: currentColor;
}

.hero-focal {
  display: flex;
  align-items: center;
  gap: 16px;
}

.hero-phone-box {
  width: 64px;
  height: 64px;
  border-radius: 16px;
  background: var(--md-scrim-soft);
  color: var(--md-primary);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.hero-focal-text {
  min-width: 0;
  flex: 1;
}

.hero-kicker {
  display: block;
  color: var(--md-on-primary-container);
}

.hero-title {
  margin: 0;
  color: var(--md-on-surface);
  line-height: 1.2;
}

.hero-sub {
  margin: 2px 0 0;
  color: var(--md-on-primary-container);
}

.hero-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  padding-top: 4px;
}

.hero-apps-pill {
  flex: 1;
  min-width: 0;
  border-radius: 9999px;
  background: var(--md-scrim-soft);
  padding: 10px 16px;
  display: flex;
  align-items: center;
  gap: 8px;
  text-align: left;
  transition: opacity var(--dur-state) var(--ease-state);
}

.hero-apps-pill:active {
  opacity: 0.85;
}

.hero-apps-ico {
  color: var(--md-primary);
  flex-shrink: 0;
}

.hero-apps-text {
  color: var(--md-on-surface);
}

.hero-switch-btn {
  padding: 10px 16px;
}

/* 2. Bento Stat Cards */
.bento-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.bento-card {
  border-radius: 16px;
  padding: 16px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 12px;
  text-align: left;
  transition: transform var(--dur-state) var(--ease-state);
}

.bento-card:active {
  transform: scale(0.98);
}

.bento-card--secondary {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
}

.bento-card--tertiary {
  background: var(--md-tertiary-container);
  color: var(--md-on-tertiary-container);
}

.bento-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.bento-badge {
  padding: 2px 8px;
  border-radius: 9999px;
  background: var(--md-scrim-soft);
  color: var(--md-on-surface);
}

.bento-body {
  min-width: 0;
}

.bento-num {
  color: var(--md-on-surface);
  line-height: 1;
}

.bento-title {
  margin-top: 4px;
}

.bento-sub {
  opacity: 0.92;
}

/* 3. Quick Settings Health Tile */
.health-tile {
  width: 100%;
  border-radius: 9999px;
  background: var(--md-surface-container-high);
  padding: 12px 16px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  text-align: left;
  transition: background var(--dur-state) var(--ease-state);
}

.health-tile:active {
  background: var(--md-surface-container-highest);
}

.health-left {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.health-ico {
  color: var(--md-success);
  flex-shrink: 0;
}

.health-ico.is-warn {
  color: var(--md-warning);
}

.health-text {
  min-width: 0;
}

.health-title {
  color: var(--md-on-surface);
}

.health-sub {
  color: var(--md-on-surface-variant);
}

.health-chevron {
  color: var(--md-on-surface-variant);
  flex-shrink: 0;
}

/* 4. Live Device Identity Card */
.identity-card {
  border-radius: 16px;
  background: var(--md-surface-container-low);
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.identity-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.identity-titles {
  min-width: 0;
}

.identity-heading {
  margin: 0;
  color: var(--md-on-surface);
}

.identity-sub {
  margin: 0;
  color: var(--md-on-surface-variant);
}

.id-toggle {
  display: inline-flex;
  padding: 2px;
  border-radius: 9999px;
  background: var(--md-surface-container-high);
  flex-shrink: 0;
}

.id-toggle-btn {
  padding: 4px 12px;
  border-radius: 9999px;
  color: var(--md-on-surface-variant);
  transition:
    background var(--dur-state) var(--ease-state),
    color var(--dur-state) var(--ease-state);
}

.id-toggle-btn.is-active {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
}

.prop-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.prop-cell {
  border-radius: 12px;
  background: var(--md-surface-container);
  padding: 12px;
  min-width: 0;
}

.prop-cell--full {
  grid-column: span 2;
}

.prop-label {
  color: var(--md-on-surface-variant);
}

.prop-val {
  color: var(--md-on-surface);
  margin-top: 2px;
}

.prop-val--primary {
  color: var(--md-primary);
}

.prop-val--tertiary {
  color: var(--md-tertiary);
}

.prop-val--muted {
  color: var(--md-on-surface-variant);
}

.break-all {
  word-break: break-all;
}
</style>
