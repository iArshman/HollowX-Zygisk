<template>
  <TopAppBar />

  <main class="st-main m3-stagger">
    <!-- 1. Compact Global Device Spoof Card -->
    <section class="global-card" :class="globalToneClass" aria-labelledby="global-spoof-heading">
      <div class="global-head">
        <div class="global-head-left">
          <span id="global-spoof-heading" class="t-title-sm global-label">Global Spoof</span>
          <span class="global-status-pill t-label-md">
            <span class="status-dot" aria-hidden="true" />
            <span>{{ globalStatusText }}</span>
          </span>
        </div>

        <M3Switch
          size="md"
          tone="on-container"
          :model-value="configStore.isGlobalEnabled"
          aria-label="Toggle Global Device Spoof"
          @update:model-value="onToggleGlobal"
        />
      </div>

      <div class="global-device-row">
        <M3ShapeBadge
          :shape="globalBadgeShape"
          :size="44"
          bg="var(--hero-emblem-bg)"
          fg="var(--hero-emblem-fg)"
          animated
        >
          <span
            class="material-symbols-outlined is-filled"
            style="font-size: 21px"
            aria-hidden="true"
          >
            {{ ssaidStore.safeMode ? 'gpp_maybe' : 'smartphone' }}
          </span>
        </M3ShapeBadge>

        <div class="global-device-copy">
          <div class="t-title-lg global-device-name truncate">{{ globalDeviceName }}</div>
          <div class="t-body-sm global-device-sub truncate">{{ globalDeviceSubtitle }}</div>
        </div>
      </div>

      <div v-if="activeFlagTags.length > 0" class="global-flags" aria-label="Active flags">
        <span v-for="tag in activeFlagTags" :key="tag" class="global-flag-pill t-label-md">
          {{ tag }}
        </span>
      </div>

      <div class="m3-connected-group global-actions">
        <button
          type="button"
          class="m3-conn-btn global-btn global-btn--primary"
          @click="openGlobalDevicePicker"
        >
          <span class="material-symbols-outlined" style="font-size: 18px" aria-hidden="true">
            swap_horiz
          </span>
          <span>{{ configStore.isGlobalEnabled ? 'Change Device' : 'Select Device' }}</span>
        </button>

        <button
          type="button"
          class="m3-conn-btn global-btn global-btn--tonal"
          @click="navStore.requestGlobalSheet()"
        >
          <span class="material-symbols-outlined" style="font-size: 18px" aria-hidden="true">
            tune
          </span>
          <span>Configure</span>
        </button>
      </div>
    </section>

    <!-- 2. Compact Per-App & SSAID Summary Tiles -->
    <section class="stats-grid" aria-label="Spoof overview">
      <button type="button" class="stat-tile" @click="navStore.navigateTo('apps')">
        <div class="stat-top">
          <M3ShapeBadge
            shape="cookie4"
            :size="36"
            bg="var(--md-primary-container)"
            fg="var(--md-on-primary-container)"
          >
            <span
              class="material-symbols-outlined is-filled"
              style="font-size: 18px"
              aria-hidden="true"
            >
              apps
            </span>
          </M3ShapeBadge>
          <span class="t-headline-md stat-num tabular">{{ customAppsCount }}</span>
        </div>
        <div class="stat-body">
          <div class="t-title-sm stat-title">Per-App Spoof</div>
          <div class="t-body-sm stat-sub truncate">{{ customAppsPreview }}</div>
        </div>
      </button>

      <button type="button" class="stat-tile" @click="navStore.navigateTo('apps')">
        <div class="stat-top">
          <M3ShapeBadge
            shape="cookie9"
            :size="36"
            bg="var(--md-tertiary-container)"
            fg="var(--md-on-tertiary-container)"
          >
            <span
              class="material-symbols-outlined is-filled"
              style="font-size: 18px"
              aria-hidden="true"
            >
              fingerprint
            </span>
          </M3ShapeBadge>
          <span class="t-headline-md stat-num tabular">{{ ssaidStore.targetCount }}</span>
        </div>
        <div class="stat-body">
          <div class="t-title-sm stat-title">Android ID (SSAID)</div>
          <div class="t-body-sm stat-sub truncate">
            {{
              ssaidStore.targetCount > 0
                ? `${ssaidStore.appliedCount} applied • ${configStore.templateCount} profiles`
                : `${configStore.templateCount} saved profile${configStore.templateCount === 1 ? '' : 's'}`
            }}
          </div>
        </div>
      </button>
    </section>

    <!-- 3. Boot-Guard & Logs Bar -->
    <button
      type="button"
      class="health-bar"
      :class="{ 'is-warn': hasHealthWarning || ssaidStore.pendingReboot }"
      @click="navStore.requestHealthSheet()"
    >
      <M3ShapeBadge
        :shape="hasHealthWarning || ssaidStore.pendingReboot ? 'sunny' : 'cookie9'"
        :size="38"
        :bg="
          hasHealthWarning || ssaidStore.pendingReboot
            ? 'var(--md-warning)'
            : 'var(--md-success-container)'
        "
        :fg="
          hasHealthWarning || ssaidStore.pendingReboot
            ? 'var(--md-on-warning)'
            : 'var(--md-on-success-container)'
        "
      >
        <span
          class="material-symbols-outlined is-filled"
          style="font-size: 19px"
          aria-hidden="true"
        >
          {{
            ssaidStore.safeMode
              ? 'gpp_maybe'
              : hasHealthWarning
                ? 'warning'
                : ssaidStore.pendingReboot
                  ? 'restart_alt'
                  : 'verified_user'
          }}
        </span>
      </M3ShapeBadge>
      <div class="health-copy">
        <div class="t-title-sm health-title truncate">{{ healthTitle }}</div>
        <div class="t-body-sm health-sub truncate">{{ healthSubtitle }}</div>
      </div>
      <span class="health-cta t-label-md">
        {{ ssaidStore.safeMode ? 'Resume' : 'Logs' }}
      </span>
    </button>

    <!-- 4. Live System Properties Inspector -->
    <section class="m3-section" aria-labelledby="inspector-heading">
      <div class="inspector-head">
        <div class="inspector-titles">
          <div class="inspector-title-line">
            <h3 id="inspector-heading" class="t-title-md inspector-heading">System Properties</h3>
            <span
              class="inspector-pill t-label-md tabular"
              :class="
                identityView === 'spoofed' && spoofedFieldCount > 0
                  ? 'inspector-pill--active'
                  : 'inspector-pill--muted'
              "
            >
              {{
                identityView === 'spoofed'
                  ? `${spoofedFieldCount}/${liveRows.length} spoofed`
                  : 'Real Hardware'
              }}
            </span>
          </div>
          <p class="t-body-sm inspector-sub">
            {{
              identityView === 'spoofed'
                ? ssaidStore.safeMode
                  ? 'Paused while Safe Mode is active'
                  : configStore.isGlobalEnabled
                    ? 'Tap any property to copy'
                    : 'Global Spoof off — showing stock properties'
                : 'Stock device properties'
            }}
          </p>
        </div>

        <div class="id-seg-wrap">
          <M3Segmented
            :model-value="identityView"
            :options="[
              { value: 'spoofed', label: 'Spoofed' },
              { value: 'original', label: 'Real' },
            ]"
            @update:model-value="onIdentityViewChange"
          />
        </div>
      </div>

      <div v-if="identityView === 'spoofed' && liveRows.length > 0" class="coverage-bar">
        <M3WavyProgress
          variant="linear"
          :value="spoofedCoverage"
          :wavy="spoofedCoverage > 0 && spoofedCoverage < 1"
          :width="320"
          :thickness="3.5"
          :color="spoofedFieldCount > 0 ? 'var(--md-primary)' : 'var(--md-outline)'"
          track-color="var(--md-surface-container-highest)"
          label="Spoofed property coverage"
        />
      </div>

      <div class="m3-group">
        <button
          v-for="row in visibleInspectorRows"
          :key="`${identityView}-${row.label}`"
          type="button"
          class="m3-group-item prop-row"
          :aria-label="`Copy ${row.label}: ${row.value || 'Unavailable'}`"
          @click="copyPropValue(row.label, row.value)"
        >
          <div class="prop-row-head">
            <span class="t-label-md prop-label">{{ row.label }}</span>
            <span
              class="prop-state t-label-md"
              :class="
                identityView === 'original'
                  ? 'prop-state--hw'
                  : row.spoofed
                    ? 'prop-state--spoofed'
                    : 'prop-state--raw'
              "
            >
              <span class="prop-dot" aria-hidden="true" />
              <span>
                {{ identityView === 'original' ? 'Real' : row.spoofed ? 'Spoofed' : 'Real' }}
              </span>
            </span>
          </div>

          <div
            class="t-mono-md prop-val"
            :class="[
              identityView === 'original'
                ? 'prop-val--hw'
                : row.spoofed
                  ? 'prop-val--spoofed'
                  : 'prop-val--raw',
              row.multiline ? 'break-all' : 'truncate',
            ]"
          >
            {{ row.value || 'Unavailable' }}
          </div>
        </button>
      </div>

      <button
        v-if="activeInspectorRows.length > COMPACT_ROW_LIMIT"
        type="button"
        class="expand-props-btn t-label-md"
        :aria-expanded="showAllProps"
        @click="showAllProps = !showAllProps"
      >
        <span>
          {{
            showAllProps
              ? 'Show fewer properties'
              : `Show all ${activeInspectorRows.length} properties`
          }}
        </span>
        <span
          class="material-symbols-outlined expand-chev"
          :class="{ 'is-open': showAllProps }"
          style="font-size: 18px"
          aria-hidden="true"
        >
          expand_more
        </span>
      </button>
    </section>

    <!-- Device Picker before enabling or changing Global Spoof -->
    <DevicePickerSheet
      v-model="globalPickerOpen"
      title="Select Global Spoof Device"
      @select="onGlobalDevicePicked"
    />
  </main>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import TopAppBar from '../components/m3/TopAppBar.vue'
import M3Switch from '../components/m3/M3Switch.vue'
import M3Segmented from '../components/m3/M3Segmented.vue'
import M3ShapeBadge from '../components/m3/M3ShapeBadge.vue'
import M3WavyProgress from '../components/m3/M3WavyProgress.vue'
import DevicePickerSheet, { type DevicePickResult } from '../components/m3/DevicePickerSheet.vue'
import { useConfigStore } from '../stores/config'
import { useAppsStore } from '../stores/apps'
import { useSsaidStore } from '../stores/ssaid'
import { useNavigationStore } from '../stores/navigation'
import { evaluateDeviceSafety } from '../utils/propSafety'
import { readRealHardwareInfo, type RealHardwareInfo } from '../utils/hardwareProps'
import { showToast } from '../utils/toast'
import type { ExpressiveShapeName } from '../utils/m3eShapes'
import type { DeviceInfo } from '../types'

const COMPACT_ROW_LIMIT = 6

const configStore = useConfigStore()
const appsStore = useAppsStore()
const ssaidStore = useSsaidStore()
const navStore = useNavigationStore()

const identityView = ref<'spoofed' | 'original'>('spoofed')
const showAllProps = ref(false)
const globalPickerOpen = ref(false)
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
  if (pkgs.length === 0) return 'No app overrides'
  const names = pkgs.slice(0, 3).map((pkg) => {
    const match = appsStore.installedApps.find((a) => a.packageName === pkg)
    if (match?.appName) return match.appName
    const tail = pkg.split('@')[0].split('.').pop() || pkg
    return tail.charAt(0).toUpperCase() + tail.slice(1)
  })
  return names.join(', ')
})

const globalToneClass = computed(() => {
  if (ssaidStore.safeMode) return 'global-card--warn'
  if (configStore.isGlobalEnabled) return 'global-card--active'
  return 'global-card--idle'
})

const globalBadgeShape = computed<ExpressiveShapeName>(() => {
  if (ssaidStore.safeMode) return 'sunny'
  if (configStore.isGlobalEnabled) return 'cookie9'
  return 'pentagon'
})

const globalStatusText = computed(() => {
  if (ssaidStore.safeMode) return 'Safe Mode'
  if (configStore.isGlobalEnabled) return 'Active'
  if (customAppsCount.value > 0) return 'Per-App Only'
  return 'Off'
})

const globalDeviceName = computed(() => {
  if (!configStore.isGlobalEnabled) {
    return customAppsCount.value > 0 ? 'Per-App Spoof Only' : 'Stock Device'
  }
  return globalSummary.value || 'No Device Selected'
})

const globalDeviceSubtitle = computed(() => {
  if (!configStore.isGlobalEnabled) {
    return customAppsCount.value > 0
      ? `${customAppsCount.value} app${customAppsCount.value === 1 ? '' : 's'} spoofed individually`
      : 'Global spoof disabled • Turn on to select a target device'
  }
  const p = effectiveGlobalProps.value
  const parts = [
    p?.brand || p?.manufacturer || '',
    p?.device || p?.model || '',
    p?.android_version ? `Android ${p.android_version}` : '',
  ].filter(Boolean)
  return parts.length > 0 ? parts.join(' • ') : 'Tap Change Device to select a profile'
})

const activeFlagTags = computed<string[]>(() => {
  if (!configStore.isGlobalEnabled || ssaidStore.safeMode) return []
  const p = effectiveGlobalProps.value
  if (!p) return []
  const tags: string[] = []
  if (p.drm_security_level) {
    tags.push(`Widevine ${String(p.drm_security_level).toUpperCase()}`)
  }
  if (p.browser_spoof) tags.push('Browser Spoof')
  if (p.hide_vpn) tags.push('Hide VPN')
  if (p.hide_adb) tags.push('Hide ADB')
  if (p.ram_gb) tags.push(`${p.ram_gb}GB RAM`)
  if (p.locale) tags.push(p.locale)
  return tags.slice(0, 4)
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

const hasHealthWarning = computed(
  () => ssaidStore.safeMode || Boolean(configStore.configHealthError) || totalAuditIssues.value > 0
)

const healthTitle = computed(() => {
  if (ssaidStore.safeMode) return 'Safe Mode Active'
  if (configStore.configHealthError) return 'Config Error'
  if (totalAuditIssues.value > 0) {
    return `${totalAuditIssues.value} Config Warning${totalAuditIssues.value === 1 ? '' : 's'}`
  }
  if (ssaidStore.pendingReboot) return 'Reboot Pending'
  return 'Boot-Guard & Logs'
})

const healthSubtitle = computed(() => {
  if (ssaidStore.safeMode) return 'Spoofing paused after failed boot • Tap to resume'
  if (configStore.configHealthError) return 'config.toml is missing or invalid • Tap to repair'
  if (totalAuditIssues.value > 0) return 'Inspect property warnings & module logs'
  if (ssaidStore.pendingReboot) return 'Reboot to apply pending SSAID changes'
  return ssaidStore.bootGuardEnabled ? 'Boot-Guard active • Clean' : 'Boot-Guard off • Clean'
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
    { label: 'Device', value: dev.val, original: hw.device, spoofed: dev.spoofed },
    { label: 'Build ID', value: bid.val, original: hw.buildId, spoofed: bid.spoofed },
    {
      label: 'Security Patch',
      value: patch.val,
      original: hw.securityPatch,
      spoofed: patch.spoofed,
    },
    {
      label: 'Build Fingerprint',
      value: fp.val,
      original: hw.fingerprint,
      spoofed: fp.spoofed,
      multiline: true,
    },
    { label: 'Manufacturer', value: mfg.val, original: hw.manufacturer, spoofed: mfg.spoofed },
    { label: 'Product', value: nm.val, original: hw.name, spoofed: nm.spoofed },
    {
      label: 'Vendor Fingerprint',
      value: vfp.val,
      original: hw.vendorFingerprint,
      spoofed: vfp.spoofed,
      multiline: true,
    },
    { label: 'Serial', value: ser.val, original: hw.serial, spoofed: ser.spoofed },
    {
      label: 'SoC Platform',
      value: socPlat.val,
      original: hw.socPlatform,
      spoofed: socPlat.spoofed,
    },
    { label: 'Hardware', value: hardw.val, original: hw.hardware, spoofed: hardw.spoofed },
  ]

  if (active && g?.drm_security_level) {
    const level = String(g.drm_security_level).toUpperCase()
    rows.splice(5, 0, {
      label: 'Widevine DRM',
      value: level,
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
    rows.push({ label: 'Hardware Specs', value: hwSummary, spoofed: true })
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
      label: 'Coordinates',
      value: `${g.location_lat.toFixed(4)}, ${g.location_lon.toFixed(4)}`,
      spoofed: true,
    })
  }
  return rows
})

const spoofedFieldCount = computed(() => liveRows.value.filter((r) => r.spoofed).length)
const spoofedCoverage = computed(() =>
  liveRows.value.length > 0 ? spoofedFieldCount.value / liveRows.value.length : 0
)

function onIdentityViewChange(val: string) {
  identityView.value = val === 'original' ? 'original' : 'spoofed'
}

const originalRows = computed<LiveRow[]>(() => {
  const hw = realHardware.value
  return [
    { label: 'Model', value: hw.model, spoofed: false },
    { label: 'Brand', value: hw.brand, spoofed: false },
    { label: 'Device', value: hw.device, spoofed: false },
    { label: 'Android Version', value: `Android ${hw.androidVersion}`, spoofed: false },
    { label: 'Android ID (SSAID)', value: hw.androidId, spoofed: false },
    { label: 'Build Fingerprint', value: hw.fingerprint, spoofed: false, multiline: true },
    { label: 'Manufacturer', value: hw.manufacturer, spoofed: false },
    { label: 'Vendor Fingerprint', value: hw.vendorFingerprint, spoofed: false, multiline: true },
    { label: 'Build ID', value: hw.buildId, spoofed: false },
    { label: 'Security Patch', value: hw.securityPatch, spoofed: false },
    { label: 'Serial', value: hw.serial, spoofed: false },
    { label: 'SoC Platform', value: hw.socPlatform, spoofed: false },
    { label: 'Hardware', value: hw.hardware, spoofed: false },
  ]
})

const activeInspectorRows = computed(() =>
  identityView.value === 'spoofed' ? liveRows.value : originalRows.value
)

const visibleInspectorRows = computed(() =>
  showAllProps.value
    ? activeInspectorRows.value
    : activeInspectorRows.value.slice(0, COMPACT_ROW_LIMIT)
)

async function copyPropValue(label: string, val: string) {
  if (!val || val === '—' || val === 'Unavailable' || val === 'Loading...') return
  try {
    await navigator.clipboard.writeText(val)
    showToast(`Copied ${label}`, 'success')
  } catch {
    showToast(`${label}: ${val}`)
  }
}

function openGlobalDevicePicker() {
  globalPickerOpen.value = true
}

/** Turning Global Spoof ON always prompts the user to choose a device first. */
async function onToggleGlobal(next: boolean) {
  if (next) {
    globalPickerOpen.value = true
    return
  }
  try {
    await configStore.setGlobalEnabled(false)
    showToast('Global Spoof off (per-app rules stay active)')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Could not update Global Spoof', 'error')
  }
}

async function onGlobalDevicePicked(result: DevicePickResult) {
  try {
    const existing = configStore.getTemplates()
    if (result.source === 'saved' && existing[result.name]) {
      await configStore.setGlobalFromTemplate(result.name)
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
      await configStore.setGlobalConfig({
        ...configStore.globalConfig,
        ...fields,
        enabled: true,
        template: undefined,
        exclude_packages: configStore.globalConfig.exclude_packages || [],
      })
    }
    showToast(
      `Global Spoof → ${result.template.marketname || result.template.model || result.name}`,
      'success'
    )
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Could not apply Global Spoof', 'error')
  }
}
</script>

<style scoped>
/* 1. Compact Global Spoof Card */
.global-card {
  position: relative;
  overflow: hidden;
  border-radius: var(--md-shape-lg);
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  backdrop-filter: var(--surface-blur);
  -webkit-backdrop-filter: var(--surface-blur);
  box-shadow: var(--surface-card-shadow);
  transition:
    background var(--dur-spring) var(--ease-state),
    border-color var(--dur-spring) var(--ease-state);
}

.global-card--idle {
  --hero-fg: var(--md-on-surface);
  --hero-fg-muted: var(--md-on-surface-variant);
  --hero-chip-bg: var(--md-surface-container-high);
  --hero-chip-fg: var(--md-on-surface-variant);
  --hero-emblem-bg: var(--md-surface-container-high);
  --hero-emblem-fg: var(--md-primary);
  --hero-btn-primary-bg: var(--md-primary);
  --hero-btn-primary-fg: var(--md-on-primary);
  --hero-btn-tonal-bg: var(--md-surface-container-high);
  --hero-btn-tonal-fg: var(--md-on-surface);
  background: var(--surface-card);
  border: 1px solid var(--surface-card-border);
}

.global-card--active {
  --hero-fg: var(--md-on-primary-container);
  --hero-fg-muted: var(--md-on-primary-container);
  --hero-chip-bg: rgba(255, 255, 255, 0.14);
  --hero-chip-fg: var(--md-on-primary-container);
  --hero-emblem-bg: var(--md-primary);
  --hero-emblem-fg: var(--md-on-primary);
  --hero-btn-primary-bg: var(--md-primary);
  --hero-btn-primary-fg: var(--md-on-primary);
  --hero-btn-tonal-bg: rgba(255, 255, 255, 0.12);
  --hero-btn-tonal-fg: var(--md-on-primary-container);
  background: color-mix(in srgb, var(--md-primary-container) 78%, transparent);
  border: 1px solid color-mix(in srgb, var(--md-primary) 28%, transparent);
}

:root[data-surface='solid'] .global-card--active {
  background: var(--md-primary-container);
  border-color: transparent;
}

:root:not(.dark) .global-card--active {
  --hero-chip-bg: rgba(0, 32, 36, 0.08);
  --hero-btn-tonal-bg: rgba(0, 32, 36, 0.09);
}

.global-card--warn {
  --hero-fg: var(--md-on-warning-container);
  --hero-fg-muted: var(--md-on-warning-container);
  --hero-chip-bg: rgba(0, 0, 0, 0.12);
  --hero-chip-fg: var(--md-on-warning-container);
  --hero-emblem-bg: var(--md-warning);
  --hero-emblem-fg: var(--md-on-warning);
  --hero-btn-primary-bg: var(--md-warning);
  --hero-btn-primary-fg: var(--md-on-warning);
  --hero-btn-tonal-bg: rgba(0, 0, 0, 0.1);
  --hero-btn-tonal-fg: var(--md-on-warning-container);
  background: var(--md-warning-container);
  border: 1px solid transparent;
}

.global-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.global-head-left {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.global-label {
  color: var(--hero-fg);
}

.global-status-pill {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 3px 9px;
  border-radius: var(--md-shape-full);
  background: var(--hero-chip-bg);
  color: var(--hero-chip-fg);
}

.status-dot {
  width: 6px;
  height: 6px;
  border-radius: 9999px;
  background: currentColor;
}

.global-device-row {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.global-device-copy {
  min-width: 0;
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.global-device-name {
  color: var(--hero-fg);
}

.global-device-sub {
  color: var(--hero-fg-muted);
  opacity: 0.82;
}

.global-flags {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.global-flag-pill {
  padding: 3px 9px;
  border-radius: var(--md-shape-full);
  background: var(--hero-chip-bg);
  color: var(--hero-chip-fg);
}

.global-actions {
  display: grid;
  grid-template-columns: 1.25fr 1fr;
}

.global-btn {
  position: relative;
  overflow: hidden;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 40px;
  padding: 8px 14px;
  font-size: 13px;
  font-weight: 560;
  white-space: nowrap;
}

.global-btn--primary {
  background: var(--hero-btn-primary-bg);
  color: var(--hero-btn-primary-fg);
}

.global-btn--tonal {
  background: var(--hero-btn-tonal-bg);
  color: var(--hero-btn-tonal-fg);
}

/* 2. Compact 2-Column Overview Tiles */
.stats-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.stat-tile {
  border-radius: var(--md-shape-lg);
  background: var(--surface-card);
  backdrop-filter: var(--surface-blur);
  -webkit-backdrop-filter: var(--surface-blur);
  border: 1px solid var(--surface-card-border);
  box-shadow: var(--surface-card-shadow);
  padding: 12px 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
  text-align: left;
  transition:
    background var(--dur-state) var(--ease-state),
    transform var(--dur-spring) var(--ease-spring);
}

.stat-tile:hover {
  background: var(--surface-card-hover);
}

.stat-tile:active {
  transform: scale(0.97);
}

.stat-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.stat-num {
  color: var(--md-on-surface);
}

.stat-body {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.stat-title {
  color: var(--md-on-surface);
}

.stat-sub {
  color: var(--md-on-surface-variant);
}

/* 3. Boot-Guard & Logs Bar */
.health-bar {
  width: 100%;
  min-height: 58px;
  border-radius: var(--md-shape-lg);
  background: var(--surface-card);
  backdrop-filter: var(--surface-blur);
  -webkit-backdrop-filter: var(--surface-blur);
  border: 1px solid var(--surface-card-border);
  box-shadow: var(--surface-card-shadow);
  padding: 10px 14px;
  display: flex;
  align-items: center;
  gap: 12px;
  text-align: left;
  transition:
    background var(--dur-state) var(--ease-state),
    transform var(--dur-spring-fast) var(--ease-spring-fast);
}

.health-bar:hover {
  background: var(--surface-card-hover);
}

.health-bar:active {
  transform: scale(0.985);
}

.health-bar.is-warn {
  background: var(--md-warning-container);
  border-color: transparent;
}

.health-copy {
  min-width: 0;
  flex: 1;
}

.health-title {
  color: var(--md-on-surface);
}

.health-sub {
  color: var(--md-on-surface-variant);
}

.health-bar.is-warn .health-title,
.health-bar.is-warn .health-sub {
  color: var(--md-on-warning-container);
}

.health-cta {
  padding: 6px 12px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  color: var(--md-on-surface);
  flex-shrink: 0;
}

.health-bar.is-warn .health-cta {
  background: var(--md-warning);
  color: var(--md-on-warning);
}

/* 4. Live System Properties Inspector */
.inspector-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
  padding: 2px 2px 4px;
  flex-wrap: wrap;
}

.inspector-titles {
  min-width: 0;
  flex: 1;
}

.inspector-title-line {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.inspector-heading {
  margin: 0;
  color: var(--md-on-surface);
}

.inspector-pill {
  padding: 2px 9px;
  border-radius: var(--md-shape-full);
}

.inspector-pill--active {
  background: var(--md-success-container);
  color: var(--md-on-success-container);
}

.inspector-pill--muted {
  background: var(--md-surface-container-high);
  color: var(--md-on-surface-variant);
}

.inspector-sub {
  margin: 2px 0 0;
  color: var(--md-on-surface-variant);
}

.id-seg-wrap {
  width: 158px;
  flex-shrink: 0;
}

.coverage-bar {
  padding: 0 2px 4px;
  display: flex;
  align-items: center;
}

.coverage-bar :deep(.m3-wavy-wrap) {
  width: 100%;
}

.prop-row {
  width: 100%;
  padding: 11px 14px;
  display: flex;
  flex-direction: column;
  gap: 3px;
  text-align: left;
  min-width: 0;
}

.prop-row:hover {
  background: var(--surface-card-hover);
}

.prop-row:active {
  background: var(--md-surface-container-high);
}

.prop-row-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.prop-label {
  color: var(--md-on-surface-variant);
}

.prop-state {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  flex-shrink: 0;
}

.prop-dot {
  width: 6px;
  height: 6px;
  border-radius: 9999px;
  background: currentColor;
}

.prop-state--spoofed {
  color: var(--md-success);
}

.prop-state--raw {
  color: var(--md-on-surface-variant);
  opacity: 0.72;
}

.prop-state--hw {
  color: var(--md-tertiary);
}

.prop-val {
  min-width: 0;
}

.prop-val--spoofed {
  color: var(--md-on-surface);
  font-weight: 500;
}

.prop-val--raw {
  color: var(--md-on-surface-variant);
}

.prop-val--hw {
  color: var(--md-on-surface);
}

.expand-props-btn {
  width: 100%;
  min-height: 42px;
  margin-top: 2px;
  border-radius: var(--md-shape-full);
  background: var(--surface-card);
  border: 1px solid var(--surface-card-border);
  color: var(--md-on-surface);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  transition:
    background var(--dur-state) var(--ease-state),
    transform var(--dur-spring-fast) var(--ease-spring-fast);
}

.expand-props-btn:hover {
  background: var(--surface-card-hover);
}

.expand-props-btn:active {
  transform: scale(0.98);
}

.expand-chev {
  transition: transform var(--dur-spring) var(--ease-spring);
}

.expand-chev.is-open {
  transform: rotate(180deg);
}

.break-all {
  word-break: break-all;
}
</style>
