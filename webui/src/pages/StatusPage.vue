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

    <!-- 4. Complete 12-Field Live Identity Inspector (Spoofed vs Original Toggle) -->
    <article class="identity-card">
      <header class="identity-header">
        <div class="identity-titles">
          <h3 class="t-title-md identity-heading">Live Identity Values</h3>
          <p class="t-body-sm identity-sub">
            {{
              identityView === 'spoofed'
                ? ssaidStore.safeMode
                  ? 'Paused — Boot-Guard Safe Mode active'
                  : configStore.isGlobalEnabled
                    ? `Configured Main Profile overrides (${spoofedFieldCount}/${liveRows.length} fields)`
                    : 'Main Profile off — tap Original or enable Main Profile'
                : 'Pre-spoof hardware snapshot from device'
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

      <!-- Live Inspector Rows -->
      <div v-if="identityView === 'spoofed'" class="live-list">
        <div v-for="row in liveRows" :key="row.label" class="live-row">
          <div class="live-row-top">
            <span class="t-title-sm live-label">{{ row.label }}</span>
            <span
              class="live-status-pill"
              :class="row.spoofed ? 'live-status-pill--spoofed' : 'live-status-pill--raw'"
            >
              {{ row.spoofed ? 'SPOOFED' : 'NOT SPOOFED' }}
            </span>
          </div>
          <div
            class="t-mono-md live-val"
            :class="[
              row.spoofed ? 'live-val--spoofed' : 'live-val--raw',
              row.multiline ? 'break-all' : 'truncate',
            ]"
          >
            {{ row.value || 'Unavailable' }}
          </div>
        </div>
      </div>

      <!-- Original Hardware Snapshot -->
      <div v-else class="live-list">
        <div v-for="row in originalRows" :key="row.label" class="live-row">
          <div class="live-row-top">
            <span class="t-title-sm live-label">{{ row.label }}</span>
            <span class="live-status-pill live-status-pill--raw">HARDWARE</span>
          </div>
          <div
            class="t-mono-md live-val live-val--tertiary"
            :class="row.multiline ? 'break-all' : 'truncate'"
          >
            {{ row.value || 'Unavailable' }}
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
import type { DeviceInfo } from '../types'

const configStore = useConfigStore()
const appsStore = useAppsStore()
const ssaidStore = useSsaidStore()
const navStore = useNavigationStore()

const identityView = ref<'spoofed' | 'original'>('spoofed')
const realHardware = ref<RealHardwareInfo>({
  model: 'Loading...',
  brand: '—',
  manufacturer: '—',
  device: '—',
  name: '—',
  fingerprint: 'Reading system properties...',
  vendorFingerprint: '—',
  buildId: '—',
  securityPatch: '—',
  serial: '—',
  socPlatform: '—',
  hardware: '—',
  androidVersion: '?',
  sdkInt: '?',
  androidId: '—',
})

onMounted(async () => {
  realHardware.value = await readRealHardwareInfo()
})

const globalSummary = computed(() => configStore.getGlobalDeviceSummary())

function parseFingerprintParts(fp?: string) {
  if (!fp) return null
  const [identity, rest] = fp.split(':')
  if (!identity || !rest) return null
  const [ver] = rest.split(':')
  if (!ver) return null
  const idParts = identity.split('/')
  const verParts = ver.split('/')
  if (idParts.length < 3 || verParts.length < 3) return null
  return {
    brand: idParts[0],
    product: idParts[1],
    device: idParts[2],
    release: verParts[0],
    buildId: verParts[1],
  }
}

const effectiveGlobalProps = computed<DeviceInfo | null>(() => {
  const g = configStore.globalConfig
  if (!g) return null
  const tpl = g.template ? configStore.getTemplate(g.template) : null
  const combined: DeviceInfo = {
    ...(tpl || {}),
    ...g,
    custom_props: {
      ...(tpl?.custom_props || {}),
      ...(g.custom_props || {}),
    },
  }
  const parsed = parseFingerprintParts(combined.fingerprint)
  if (parsed) {
    if (!combined.brand) combined.brand = parsed.brand
    if (!combined.product) combined.product = parsed.product
    if (!combined.device) combined.device = parsed.device
    if (!combined.build_id) combined.build_id = parsed.buildId
    if (!combined.android_version) combined.android_version = parsed.release
  }
  if (!combined.name && combined.product) combined.name = combined.product
  if (!combined.product && combined.name) combined.product = combined.name
  return combined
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
  if (configStore.isGlobalEnabled) return 'Global + Per-App Active'
  if (customAppsCount.value > 0) return 'Per-App Only Active'
  return 'Global Off • Ready'
})

const heroStatusClass = computed(() => {
  if (ssaidStore.safeMode) return 'status-pill--warn'
  if (configStore.isGlobalEnabled || customAppsCount.value > 0) return 'status-pill--success'
  return 'status-pill--muted'
})

const heroDeviceName = computed(() => {
  if (!configStore.isGlobalEnabled) {
    return customAppsCount.value > 0 ? 'Per-App Only Mode' : 'Global Profile Off'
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
      ? `${customAppsCount.value} custom app(s) still spoofing independently`
      : 'Turn ON for whole device, or pick apps in Apps tab'
  }
  const p = effectiveGlobalProps.value
  const parts = [
    p?.android_version ? `Android ${p.android_version}` : '',
    p?.device || p?.model || '',
    formatPatchShort(p?.security_patch) || (p?.brand ? p.brand : ''),
  ].filter(Boolean)
  const base = parts.length > 0 ? parts.join(' • ') : 'Tap Switch to choose a phone profile'
  return customAppsCount.value > 0 ? `${base} • Per-app rules override` : base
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
  return ssaidStore.bootGuardEnabled
    ? 'Config loaded • Boot-Guard armed'
    : 'Config loaded • No warnings'
})

interface LiveRow {
  label: string
  value: string
  original?: string
  spoofed: boolean
  multiline?: boolean
}

const liveRows = computed<LiveRow[]>(() => {
  const active = configStore.isGlobalEnabled && !ssaidStore.safeMode
  const g = effectiveGlobalProps.value
  const cp = g?.custom_props || {}
  const hw = realHardware.value

  const pick = (
    spoofVal: string | undefined,
    realVal: string
  ): { val: string; spoofed: boolean } => {
    const clean = spoofVal?.trim()
    if (active && clean && clean !== '__DELETE__') {
      return { val: clean === '__EMPTY__' ? '' : clean, spoofed: true }
    }
    return { val: realVal, spoofed: false }
  }

  const m = pick(g?.model || cp['ro.product.model'], hw.model)
  const b = pick(g?.brand || cp['ro.product.brand'], hw.brand)
  const mfg = pick(g?.manufacturer || cp['ro.product.manufacturer'], hw.manufacturer)
  const dev = pick(g?.device || cp['ro.product.device'], hw.device)
  const nm = pick(g?.product || g?.name || cp['ro.product.name'], hw.name)
  const fp = pick(g?.fingerprint || cp['ro.build.fingerprint'], hw.fingerprint)
  const vfp = pick(
    g?.vendor_fingerprint || cp['ro.vendor.build.fingerprint'] || g?.fingerprint,
    hw.vendorFingerprint
  )
  const bid = pick(g?.build_id || cp['ro.build.id'], hw.buildId)
  const patch = pick(g?.security_patch || cp['ro.build.version.security_patch'], hw.securityPatch)
  const ser = pick(g?.serial || cp['ro.serialno'], hw.serial)
  const socPlat = pick(g?.soc_platform || cp['ro.board.platform'], hw.socPlatform)
  const hardw = pick(g?.hardware || cp['ro.hardware'], hw.hardware)

  const rows: LiveRow[] = [
    { label: 'Model', value: m.val, original: hw.model, spoofed: m.spoofed },
    { label: 'Brand', value: b.val, original: hw.brand, spoofed: b.spoofed },
    { label: 'Manufacturer', value: mfg.val, original: hw.manufacturer, spoofed: mfg.spoofed },
    { label: 'Device', value: dev.val, original: hw.device, spoofed: dev.spoofed },
    { label: 'Name', value: nm.val, original: hw.name, spoofed: nm.spoofed },
    {
      label: 'Build fingerprint',
      value: fp.val,
      original: hw.fingerprint,
      spoofed: fp.spoofed,
      multiline: true,
    },
    {
      label: 'Vendor fingerprint',
      value: vfp.val,
      original: hw.vendorFingerprint,
      spoofed: vfp.spoofed,
      multiline: true,
    },
    { label: 'Build ID', value: bid.val, original: hw.buildId, spoofed: bid.spoofed },
    {
      label: 'Security patch',
      value: patch.val,
      original: hw.securityPatch,
      spoofed: patch.spoofed,
    },
    { label: 'Serial', value: ser.val, original: hw.serial, spoofed: ser.spoofed },
    {
      label: 'SoC platform',
      value: socPlat.val,
      original: hw.socPlatform,
      spoofed: socPlat.spoofed,
    },
    { label: 'Hardware', value: hardw.val, original: hw.hardware, spoofed: hardw.spoofed },
  ]

  if (active && g?.drm_security_level) {
    rows.push({
      label: 'Widevine DRM',
      value: String(g.drm_security_level).toUpperCase(),
      spoofed: true,
    })
  }
  if (active && (g?.ram_gb || g?.storage_gb || g?.battery_mah)) {
    const hwSummary = [
      g?.ram_gb ? `${g.ram_gb}GB RAM` : '',
      g?.storage_gb ? `${g.storage_gb}GB Storage` : '',
      g?.battery_mah ? `${g.battery_mah}mAh` : '',
    ]
      .filter(Boolean)
      .join(' • ')
    rows.push({ label: 'Hardware VFS', value: hwSummary, spoofed: true })
  }
  if (active && (g?.gpu_renderer || g?.gl_version)) {
    rows.push({
      label: 'GPU / OpenGL',
      value: [g?.gpu_vendor, g?.gpu_renderer, g?.gl_version].filter(Boolean).join(' • '),
      spoofed: true,
    })
  }
  if (active && g?.wifi_mac) {
    rows.push({ label: 'Wi-Fi MAC', value: g.wifi_mac, spoofed: true })
  }
  if (active && g?.location_lat !== undefined && g?.location_lon !== undefined) {
    rows.push({
      label: 'GPS Location',
      value: `${g.location_lat.toFixed(4)}, ${g.location_lon.toFixed(4)}`,
      spoofed: true,
    })
  }
  return rows
})

const spoofedFieldCount = computed(() => liveRows.value.filter((r) => r.spoofed).length)

const originalRows = computed<LiveRow[]>(() => {
  const hw = realHardware.value
  return [
    { label: 'Real Model', value: hw.model, spoofed: false },
    { label: 'Real Brand', value: hw.brand, spoofed: false },
    { label: 'Real Manufacturer', value: hw.manufacturer, spoofed: false },
    { label: 'Real Device', value: hw.device, spoofed: false },
    {
      label: 'Android / SDK',
      value: `Android ${hw.androidVersion} (SDK ${hw.sdkInt})`,
      spoofed: false,
    },
    { label: 'Android ID (SSAID)', value: hw.androidId, spoofed: false },
    { label: 'Original Build Fingerprint', value: hw.fingerprint, spoofed: false, multiline: true },
    {
      label: 'Original Vendor Fingerprint',
      value: hw.vendorFingerprint,
      spoofed: false,
      multiline: true,
    },
    { label: 'Build ID', value: hw.buildId, spoofed: false },
    { label: 'Security Patch', value: hw.securityPatch, spoofed: false },
    { label: 'Serial', value: hw.serial, spoofed: false },
    { label: 'SoC Platform', value: hw.socPlatform, spoofed: false },
    { label: 'Hardware', value: hw.hardware, spoofed: false },
  ]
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

/* 4. Live Device Identity Inspector */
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

.live-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.live-row {
  border-radius: 12px;
  background: var(--md-surface-container);
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.live-row-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.live-label {
  color: var(--md-on-surface);
}

.live-status-pill {
  padding: 2px 8px;
  border-radius: 9999px;
  font-size: 10px;
  line-height: 14px;
  font-weight: 700;
  letter-spacing: 0.5px;
  flex-shrink: 0;
}

.live-status-pill--spoofed {
  background: var(--md-success-container);
  color: var(--md-on-success-container);
}

.live-status-pill--raw {
  background: var(--md-surface-container-high);
  color: var(--md-on-surface-variant);
}

.live-val {
  min-width: 0;
}

.live-val--spoofed {
  color: var(--md-primary);
}

.live-val--raw {
  color: var(--md-on-surface-variant);
}

.live-val--tertiary {
  color: var(--md-tertiary);
}

.live-orig {
  color: var(--md-on-surface-variant);
  opacity: 0.78;
}

.break-all {
  word-break: break-all;
}
</style>
