<template>
  <TopAppBar />

  <main class="st-main m3-stagger">
    <!-- 1. Sculptural Material 3 Expressive Hero Identity Stage -->
    <section class="hero-stage" :class="heroToneClass" aria-labelledby="hero-device-heading">
      <div class="hero-top">
        <span class="hero-status-chip t-label-md">
          <span
            class="material-symbols-outlined is-filled"
            style="font-size: 16px"
            aria-hidden="true"
          >
            {{ heroStatusIcon }}
          </span>
          <span>{{ heroStatusText }}</span>
        </span>

        <M3Switch
          size="lg"
          tone="on-container"
          :model-value="configStore.isGlobalEnabled"
          aria-label="Toggle main profile spoofing"
          @update:model-value="onToggleGlobal"
        />
      </div>

      <div class="hero-identity">
        <M3ShapeBadge
          :shape="heroBadgeShape"
          :size="60"
          bg="var(--hero-emblem-bg)"
          fg="var(--hero-emblem-fg)"
          animated
          :slow-spin="configStore.isGlobalEnabled && !ssaidStore.safeMode"
        >
          <span
            class="material-symbols-outlined is-filled"
            style="font-size: 28px"
            aria-hidden="true"
          >
            {{ ssaidStore.safeMode ? 'gpp_maybe' : 'smartphone' }}
          </span>
        </M3ShapeBadge>

        <div class="hero-copy">
          <span class="t-label-sm hero-kicker">{{ heroKicker }}</span>
          <h2 id="hero-device-heading" class="t-display hero-title">
            {{ heroDeviceName }}
          </h2>
          <p class="t-body-sm hero-sub">{{ heroDeviceSubtitle }}</p>
        </div>
      </div>

      <!-- Glanceable Active Shields Strip -->
      <div v-if="activeShieldTags.length > 0" class="hero-shields" aria-label="Active shields">
        <span v-for="tag in activeShieldTags" :key="tag" class="hero-shield-tag t-label-md">
          {{ tag }}
        </span>
      </div>

      <div class="m3-connected-group hero-actions">
        <button
          type="button"
          class="m3-conn-btn hero-btn hero-btn--primary"
          @click="navStore.requestGlobalSheet()"
        >
          <span class="material-symbols-outlined" style="font-size: 19px" aria-hidden="true">
            swap_horiz
          </span>
          <span>{{ configStore.isGlobalEnabled ? 'Switch Profile' : 'Choose Profile' }}</span>
        </button>

        <button
          type="button"
          class="m3-conn-btn hero-btn hero-btn--tonal"
          @click="navStore.navigateTo('apps')"
        >
          <span class="material-symbols-outlined" style="font-size: 19px" aria-hidden="true">
            apps
          </span>
          <span>{{ heroAppsLabel }}</span>
        </button>
      </div>
    </section>

    <!-- 2. Harmonious Tonal Bento Metrics -->
    <section class="bento-grid" aria-label="Quick overview">
      <button type="button" class="metric-tile" @click="navStore.navigateTo('apps')">
        <div class="metric-top">
          <M3ShapeBadge
            shape="cookie4"
            :size="44"
            bg="var(--md-primary-container)"
            fg="var(--md-on-primary-container)"
            animated
          >
            <span
              class="material-symbols-outlined is-filled"
              style="font-size: 20px"
              aria-hidden="true"
            >
              tune
            </span>
          </M3ShapeBadge>
          <span
            class="material-symbols-outlined metric-arrow"
            style="font-size: 18px"
            aria-hidden="true"
          >
            north_east
          </span>
        </div>
        <div class="metric-body">
          <div class="t-display-lg metric-num tabular">{{ customAppsCount }}</div>
          <div class="t-title-sm metric-title">Custom Apps</div>
          <div class="t-body-sm metric-sub truncate">{{ customAppsPreview }}</div>
        </div>
      </button>

      <button type="button" class="metric-tile" @click="navStore.navigateTo('identity')">
        <div class="metric-top">
          <M3ShapeBadge
            shape="cookie9"
            :size="44"
            bg="var(--md-tertiary-container)"
            fg="var(--md-on-tertiary-container)"
            animated
          >
            <span
              class="material-symbols-outlined is-filled"
              style="font-size: 20px"
              aria-hidden="true"
            >
              fingerprint
            </span>
          </M3ShapeBadge>
          <span
            class="material-symbols-outlined metric-arrow"
            style="font-size: 18px"
            aria-hidden="true"
          >
            north_east
          </span>
        </div>
        <div class="metric-body">
          <div class="t-display-lg metric-num tabular">{{ ssaidStore.targetCount }}</div>
          <div class="t-title-sm metric-title">Private IDs</div>
          <div class="t-body-sm metric-sub truncate">
            {{
              ssaidStore.targetCount > 0
                ? `${ssaidStore.appliedCount} active • ${configStore.templateCount} ${configStore.templateCount === 1 ? 'profile' : 'profiles'}`
                : `${configStore.templateCount} saved profile${configStore.templateCount === 1 ? '' : 's'}`
            }}
          </div>
        </div>
      </button>
    </section>

    <!-- 3. System Health & Boot-Guard Bar -->
    <button
      type="button"
      class="health-bar"
      :class="{ 'is-warn': hasHealthWarning || ssaidStore.pendingReboot }"
      @click="navStore.requestHealthSheet()"
    >
      <M3ShapeBadge
        :shape="hasHealthWarning || ssaidStore.pendingReboot ? 'sunny' : 'cookie9'"
        :size="44"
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
        animated
      >
        <span
          class="material-symbols-outlined is-filled"
          style="font-size: 20px"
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
        {{ ssaidStore.safeMode ? 'Resume' : 'Details' }}
      </span>
    </button>

    <!-- 4. Segmented Live Device Identity Inspector -->
    <section class="m3-section" aria-labelledby="inspector-heading">
      <div class="inspector-head">
        <div class="inspector-titles">
          <div class="inspector-title-line">
            <h3 id="inspector-heading" class="t-title-lg inspector-heading">What Apps See</h3>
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
                  ? `${spoofedFieldCount}/${liveRows.length} disguised`
                  : 'Real Phone'
              }}
            </span>
          </div>
          <p class="t-body-sm inspector-sub">
            {{
              identityView === 'spoofed'
                ? ssaidStore.safeMode
                  ? 'Paused while Safe Mode is active'
                  : configStore.isGlobalEnabled
                    ? 'Tap any item to copy • Showing your active profile'
                    : 'Main Profile is off — apps see your real phone'
                : "Your phone's real hardware details"
            }}
          </p>
        </div>

        <div class="id-seg-wrap">
          <M3Segmented
            :model-value="identityView"
            :options="[
              { value: 'spoofed', label: 'Active' },
              { value: 'original', label: 'Real' },
            ]"
            @update:model-value="onIdentityViewChange"
          />
        </div>
      </div>

      <!-- M3E Wavy Disguise Coverage Indicator -->
      <div v-if="identityView === 'spoofed' && liveRows.length > 0" class="coverage-bar">
        <M3WavyProgress
          variant="linear"
          :value="spoofedCoverage"
          :wavy="spoofedCoverage > 0 && spoofedCoverage < 1"
          :width="320"
          :thickness="4"
          :color="spoofedFieldCount > 0 ? 'var(--md-primary)' : 'var(--md-outline)'"
          track-color="var(--md-surface-container-highest)"
          label="Identity disguise coverage"
        />
      </div>

      <!-- Segmented Material 3 Expressive Property Rows -->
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
                {{ identityView === 'original' ? 'Real' : row.spoofed ? 'Disguised' : 'Real' }}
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
            showAllProps ? 'Show fewer details' : `Show all ${activeInspectorRows.length} details`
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
  </main>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import TopAppBar from '../components/m3/TopAppBar.vue'
import M3Switch from '../components/m3/M3Switch.vue'
import M3Segmented from '../components/m3/M3Segmented.vue'
import M3ShapeBadge from '../components/m3/M3ShapeBadge.vue'
import M3WavyProgress from '../components/m3/M3WavyProgress.vue'
import { useConfigStore } from '../stores/config'
import { useAppsStore } from '../stores/apps'
import { useSsaidStore } from '../stores/ssaid'
import { useNavigationStore } from '../stores/navigation'
import { evaluateDeviceSafety } from '../utils/propSafety'
import { readRealHardwareInfo, type RealHardwareInfo } from '../utils/hardwareProps'
import { OFFLINE_DEVICE_PRESETS, presetToTemplate } from '../utils/offlinePresets'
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

const heroToneClass = computed(() => {
  if (ssaidStore.safeMode) return 'hero-stage--warn'
  if (configStore.isGlobalEnabled) return 'hero-stage--active'
  return 'hero-stage--idle'
})

const heroBadgeShape = computed<ExpressiveShapeName>(() => {
  if (ssaidStore.safeMode) return 'sunny'
  if (configStore.isGlobalEnabled) return 'softBurst'
  return 'pentagon'
})

const heroStatusIcon = computed(() => {
  if (ssaidStore.safeMode) return 'warning'
  if (configStore.isGlobalEnabled) return 'verified_user'
  if (customAppsCount.value > 0) return 'shield_lock'
  return 'pause_circle'
})

const heroStatusText = computed(() => {
  if (ssaidStore.safeMode) return 'Safe Mode'
  if (configStore.isGlobalEnabled) return 'Active'
  if (customAppsCount.value > 0) return 'Per-App Only'
  return 'Off'
})

const heroKicker = computed(() => {
  if (ssaidStore.safeMode) return 'AUTO-RECOVERY ACTIVE'
  if (configStore.isGlobalEnabled) return 'ACTIVE PHONE IDENTITY'
  return 'PHONE IDENTITY PAUSED'
})

const heroDeviceName = computed(() => {
  if (!configStore.isGlobalEnabled) {
    return customAppsCount.value > 0 ? 'Per-App Mode' : 'Real Phone'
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
      ? `${customAppsCount.value} app${customAppsCount.value === 1 ? '' : 's'} using custom identities`
      : 'Turn ON to disguise your phone for all apps, or customize individual apps'
  }
  const p = effectiveGlobalProps.value
  const parts = [
    p?.android_version ? `Android ${p.android_version}` : '',
    p?.device || p?.model || '',
    formatPatchShort(p?.security_patch) || (p?.brand ? p.brand : ''),
  ].filter(Boolean)
  return parts.length > 0 ? parts.join(' • ') : 'Tap Switch Profile to choose a phone'
})

const activeShieldTags = computed<string[]>(() => {
  if (!configStore.isGlobalEnabled || ssaidStore.safeMode) return []
  const p = effectiveGlobalProps.value
  if (!p) return []
  const tags: string[] = []
  if (p.drm_security_level) {
    tags.push(String(p.drm_security_level).toUpperCase() === 'L1' ? 'Streaming HD' : 'Streaming SD')
  }
  if (p.browser_spoof) tags.push('Browser Privacy')
  if (p.hide_vpn) tags.push('VPN Hidden')
  if (p.hide_adb) tags.push('Dev Mode Hidden')
  if (p.ram_gb) tags.push(`${p.ram_gb}GB RAM`)
  if (p.location_lat !== undefined && p.location_lon !== undefined) tags.push('Custom Location')
  if (p.locale) tags.push(p.locale)
  if (customAppsCount.value > 0)
    tags.push(`${customAppsCount.value} Custom App${customAppsCount.value === 1 ? '' : 's'}`)
  return tags.slice(0, 5)
})

const heroAppsLabel = computed(() => {
  const custom = customAppsCount.value
  if (custom > 0) return `Apps (${custom})`
  return 'Manage Apps'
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
  if (configStore.configHealthError) return 'Configuration Error'
  if (totalAuditIssues.value > 0) {
    return `${totalAuditIssues.value} Profile Notice${totalAuditIssues.value === 1 ? '' : 's'}`
  }
  if (ssaidStore.pendingReboot) return 'Restart Recommended'
  return 'Protection & Activity'
})

const healthSubtitle = computed(() => {
  if (ssaidStore.safeMode) return 'Protection paused after startup issues • Tap to resume'
  if (configStore.configHealthError)
    return 'config.toml is missing, empty, or invalid • Tap to repair'
  if (totalAuditIssues.value > 0) return 'Review profile notices and recent activity'
  if (ssaidStore.pendingReboot) return 'Restart your phone to apply new Private App IDs'
  return ssaidStore.bootGuardEnabled
    ? 'Auto-Recovery on • All good'
    : 'Ready • Everything looks good'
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
      label: 'Security patch',
      value: patch.val,
      original: hw.securityPatch,
      spoofed: patch.spoofed,
    },
    {
      label: 'System Fingerprint',
      value: fp.val,
      original: hw.fingerprint,
      spoofed: fp.spoofed,
      multiline: true,
    },
    { label: 'Manufacturer', value: mfg.val, original: hw.manufacturer, spoofed: mfg.spoofed },
    { label: 'Product Name', value: nm.val, original: hw.name, spoofed: nm.spoofed },
    {
      label: 'Vendor Fingerprint',
      value: vfp.val,
      original: hw.vendorFingerprint,
      spoofed: vfp.spoofed,
      multiline: true,
    },
    { label: 'Serial Number', value: ser.val, original: hw.serial, spoofed: ser.spoofed },
    {
      label: 'Chipset Platform',
      value: socPlat.val,
      original: hw.socPlatform,
      spoofed: socPlat.spoofed,
    },
    { label: 'Hardware', value: hardw.val, original: hw.hardware, spoofed: hardw.spoofed },
  ]

  if (active && g?.drm_security_level) {
    const level = String(g.drm_security_level).toUpperCase()
    rows.splice(5, 0, {
      label: 'Streaming Quality',
      value: level === 'L1' ? 'HD (L1)' : 'Standard (L3)',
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
      label: 'Graphics',
      value: [g?.gpu_vendor, g?.gpu_renderer, g?.gl_version].filter(Boolean).join(' • '),
      spoofed: true,
    })
  }
  if (active && g?.wifi_mac) {
    rows.push({ label: 'Wi-Fi Address', value: g.wifi_mac, spoofed: true })
  }
  if (active && g?.location_lat !== undefined && g?.location_lon !== undefined) {
    rows.push({
      label: 'Location',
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
    { label: 'Real Model', value: hw.model, spoofed: false },
    { label: 'Real Brand', value: hw.brand, spoofed: false },
    { label: 'Real Device', value: hw.device, spoofed: false },
    {
      label: 'Android Version',
      value: `Android ${hw.androidVersion}`,
      spoofed: false,
    },
    { label: 'Device ID', value: hw.androidId, spoofed: false },
    { label: 'Real System Fingerprint', value: hw.fingerprint, spoofed: false, multiline: true },
    { label: 'Real Manufacturer', value: hw.manufacturer, spoofed: false },
    {
      label: 'Real Vendor Fingerprint',
      value: hw.vendorFingerprint,
      spoofed: false,
      multiline: true,
    },
    { label: 'Build ID', value: hw.buildId, spoofed: false },
    { label: 'Security Patch', value: hw.securityPatch, spoofed: false },
    { label: 'Serial Number', value: hw.serial, spoofed: false },
    { label: 'Chipset Platform', value: hw.socPlatform, spoofed: false },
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
    showToast(next ? 'Main Profile turned on' : 'Main Profile paused (Per-App settings stay on)')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Could not update Main Profile', 'error')
  }
}
</script>

<style scoped>
/* 1. Sculptural Material 3 Expressive Hero Stage */
.hero-stage {
  position: relative;
  overflow: hidden;
  border-radius: var(--md-shape-xl);
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 18px;
  transition:
    background var(--dur-spring) var(--ease-state),
    border-color var(--dur-spring) var(--ease-state);
}

.hero-stage--idle {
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
  background: var(--md-surface-container-low);
  border: 1px solid var(--md-outline-subtle);
}

.hero-stage--active {
  --hero-fg: var(--md-on-primary-container);
  --hero-fg-muted: var(--md-on-primary-container);
  --hero-chip-bg: rgba(255, 255, 255, 0.16);
  --hero-chip-fg: var(--md-on-primary-container);
  --hero-emblem-bg: var(--md-primary);
  --hero-emblem-fg: var(--md-on-primary);
  --hero-btn-primary-bg: var(--md-primary);
  --hero-btn-primary-fg: var(--md-on-primary);
  --hero-btn-tonal-bg: rgba(255, 255, 255, 0.14);
  --hero-btn-tonal-fg: var(--md-on-primary-container);
  background:
    radial-gradient(120% 100% at 96% 4%, rgba(255, 255, 255, 0.14) 0%, transparent 56%),
    var(--md-primary-container);
  border: 1px solid transparent;
}

:root:not(.dark) .hero-stage--active {
  --hero-chip-bg: rgba(0, 32, 36, 0.08);
  --hero-btn-tonal-bg: rgba(0, 32, 36, 0.09);
  background:
    radial-gradient(120% 100% at 96% 4%, rgba(255, 255, 255, 0.55) 0%, transparent 58%),
    var(--md-primary-container);
}

.hero-stage--warn {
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

.hero-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.hero-status-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 13px;
  border-radius: var(--md-shape-full);
  background: var(--hero-chip-bg);
  color: var(--hero-chip-fg);
}

.hero-identity {
  display: flex;
  align-items: flex-start;
  gap: 15px;
}

.hero-emblem {
  width: 56px;
  height: 56px;
  border-radius: 18px;
  background: var(--hero-emblem-bg);
  color: var(--hero-emblem-fg);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  transition:
    border-radius var(--dur-spring) var(--ease-spring),
    transform var(--dur-spring) var(--ease-spring);
}

.hero-emblem.is-active {
  border-radius: 26px 26px 26px 10px;
}

.hero-copy {
  min-width: 0;
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.hero-kicker {
  color: var(--hero-fg-muted);
  opacity: 0.78;
}

.hero-title {
  margin: 0;
  color: var(--hero-fg);
  word-break: break-word;
}

.hero-sub {
  margin: 1px 0 0;
  color: var(--hero-fg-muted);
  opacity: 0.86;
}

.hero-shields {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.hero-shield-tag {
  padding: 4px 11px;
  border-radius: var(--md-shape-full);
  background: var(--hero-chip-bg);
  color: var(--hero-chip-fg);
}

.hero-actions {
  display: grid;
  grid-template-columns: 1.25fr 1fr;
  padding-top: 2px;
}

.hero-btn {
  position: relative;
  overflow: hidden;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  min-height: 48px;
  padding: 10px 16px;
  font-size: 13.5px;
  font-weight: 600;
  white-space: nowrap;
}

.hero-btn--primary {
  background: var(--hero-btn-primary-bg);
  color: var(--hero-btn-primary-fg);
}

.hero-btn--tonal {
  background: var(--hero-btn-tonal-bg);
  color: var(--hero-btn-tonal-fg);
}

/* 2. Harmonious Tonal Bento Metrics */
.bento-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.metric-tile {
  position: relative;
  overflow: hidden;
  border-radius: var(--md-shape-lg);
  background: var(--md-surface-container-low);
  border: 1px solid var(--md-outline-subtle);
  padding: 16px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 14px;
  text-align: left;
  transition:
    background var(--dur-state) var(--ease-state),
    transform var(--dur-spring) var(--ease-spring),
    border-radius var(--dur-spring) var(--ease-spring),
    border-color var(--dur-state) var(--ease-state);
}

.metric-tile:hover {
  background: var(--md-surface-container);
  transform: translateY(-2px);
}

.metric-tile:hover .metric-arrow {
  transform: translate(2px, -2px);
  opacity: 1;
  color: var(--md-primary);
}

.metric-tile:active {
  transform: scale(0.96);
  border-radius: calc(var(--md-shape-md) + 4px);
}

.metric-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.metric-arrow {
  color: var(--md-on-surface-variant);
  opacity: 0.7;
  transition:
    transform var(--dur-spring) var(--ease-spring),
    color var(--dur-state) var(--ease-state),
    opacity var(--dur-state) var(--ease-state);
}

.metric-body {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.metric-num {
  color: var(--md-on-surface);
}

.metric-title {
  margin-top: 2px;
  color: var(--md-on-surface);
}

.metric-sub {
  color: var(--md-on-surface-variant);
}

/* 3. System Health & Boot-Guard Bar */
.health-bar {
  width: 100%;
  min-height: 66px;
  border-radius: var(--md-shape-lg);
  background: var(--md-surface-container-low);
  border: 1px solid var(--md-outline-subtle);
  padding: 12px 14px;
  display: flex;
  align-items: center;
  gap: 12px;
  text-align: left;
  transition:
    background var(--dur-state) var(--ease-state),
    transform var(--dur-spring-fast) var(--ease-spring-fast),
    border-radius var(--dur-spring) var(--ease-spring);
}

.health-bar:hover {
  background: var(--md-surface-container);
}

.health-bar:active {
  transform: scale(0.98);
  border-radius: var(--md-shape-md);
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
  padding: 7px 14px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  color: var(--md-on-surface);
  flex-shrink: 0;
}

.health-bar.is-warn .health-cta {
  background: var(--md-warning);
  color: var(--md-on-warning);
}

/* 4. Segmented Live Identity Inspector */
.inspector-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
  padding: 2px 4px 4px;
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
  padding: 3px 10px;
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
  margin: 3px 0 0;
  color: var(--md-on-surface-variant);
}

.id-seg-wrap {
  width: 164px;
  flex-shrink: 0;
}

.coverage-bar {
  padding: 0 4px 4px;
  display: flex;
  align-items: center;
}

.coverage-bar :deep(.m3-wavy-wrap) {
  width: 100%;
}

.prop-row {
  width: 100%;
  padding: 13px 16px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  text-align: left;
  min-width: 0;
}

.prop-row:hover {
  background: var(--md-surface-container);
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
  font-weight: 550;
}

.prop-val--raw {
  color: var(--md-on-surface-variant);
}

.prop-val--hw {
  color: var(--md-on-surface);
}

.expand-props-btn {
  width: 100%;
  min-height: 46px;
  margin-top: 2px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  color: var(--md-on-surface);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  transition:
    background var(--dur-state) var(--ease-state),
    transform var(--dur-spring-fast) var(--ease-spring-fast),
    border-radius var(--dur-spring) var(--ease-spring);
}

.expand-props-btn:hover {
  background: var(--md-surface-container-highest);
}

.expand-props-btn:active {
  transform: scale(0.98);
  border-radius: var(--md-shape-md);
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
