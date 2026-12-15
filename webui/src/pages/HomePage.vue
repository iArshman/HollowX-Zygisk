<template>
  <div class="hx-page">
    <header class="hx-top-bar">
      <h1 class="hx-page-title">HollowX</h1>
      <span class="version-label mono">{{ configStore.moduleVersion || 'v2.0.0' }}</span>
    </header>

    <!-- Dominant Hero Banner -->
    <section class="hero-banner" :class="{ 'hero-banner--error': ssaidStore.safeMode }">
      <div class="hero-top">
        <div class="hero-icon">
          <ShieldAlert v-if="ssaidStore.safeMode" :size="26" />
          <ShieldCheck v-else :size="26" />
        </div>
        <div class="hero-text">
          <h2 class="hero-title">
            {{ ssaidStore.safeMode ? t('home.safe_mode') : t('home.active') }}
          </h2>
          <p class="hero-sub">
            {{ ssaidStore.safeMode ? t('home.safe_mode_desc') : activeModeSummary }}
          </p>
        </div>
      </div>

      <div class="hero-actions">
        <button
          v-if="ssaidStore.safeMode"
          type="button"
          class="hx-btn hx-btn--filled"
          @click="handleResumeNormal"
        >
          {{ t('home.safe_mode_resume') }}
        </button>
        <template v-else>
          <button type="button" class="hx-btn hx-btn--filled" @click="navStore.navigateTo('apps')">
            <Smartphone :size="17" />
            {{ t('home.cta_spoof') }}
          </button>
          <button type="button" class="hx-btn hx-btn--tonal" @click="navStore.requestOpenGlobal()">
            <Globe :size="17" />
            {{ t('home.cta_global') }}
          </button>
        </template>
      </div>
    </section>

    <!-- Compact 3-Metric Strip (Unboxed Tabular Numbers) -->
    <section class="metric-strip">
      <button type="button" class="metric-tile" @click="navStore.navigateTo('apps')">
        <span class="metric-value tabular">{{ configStore.configuredAppCount }}</span>
        <span class="metric-label">{{ t('home.metrics.apps') }}</span>
      </button>
      <button type="button" class="metric-tile" @click="navStore.navigateTo('profiles')">
        <span class="metric-value tabular">{{ configStore.templateCount }}</span>
        <span class="metric-label">{{ t('home.metrics.profiles') }}</span>
      </button>
      <button type="button" class="metric-tile" @click="navStore.navigateTo('settings')">
        <span class="metric-value tabular" :class="{ 'metric-warn': safetyIssueCount > 0 }">
          {{ safetyIssueCount === 0 ? t('home.metrics.clean') : safetyIssueCount }}
        </span>
        <span class="metric-label">{{ t('home.metrics.safety') }}</span>
      </button>
    </section>

    <!-- Global Spoofing Card (Simultaneous Global + Per-App Control) -->
    <div class="hx-section-label">{{ t('home.global_section') }}</div>
    <section class="hx-group">
      <div class="hx-row hx-row--clickable" @click="navStore.requestOpenGlobal()">
        <div class="hx-row-icon" :class="configStore.isGlobalEnabled ? 'hx-row-icon--primary' : ''">
          <Globe :size="20" />
        </div>
        <div class="hx-row-body">
          <span class="hx-row-title">{{ t('home.global_title') }}</span>
          <span class="hx-row-sub">{{ globalSubtitle }}</span>
        </div>
        <M3Switch
          :model-value="configStore.isGlobalEnabled"
          aria-label="Toggle Global Spoofing"
          @change="handleToggleGlobal"
        />
      </div>
    </section>

    <!-- Active Per-App Overrides Quick Access -->
    <div class="hx-section-label">{{ t('home.active_apps_section') }}</div>
    <section class="hx-group">
      <template v-if="activeOverrides.length > 0">
        <button
          v-for="item in activeOverrides"
          :key="item.packageName"
          type="button"
          class="hx-row hx-row--clickable"
          @click="navStore.openAppEditor(item.packageName)"
        >
          <div class="hx-row-icon hx-row-icon--primary">
            <Smartphone :size="19" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">{{ item.appName }}</span>
            <span class="hx-row-sub">
              {{ item.summary }}
            </span>
          </div>
          <ChevronRight :size="18" class="hx-row-trail" />
        </button>
      </template>
      <div v-else class="empty-row">
        {{ t('home.no_active_apps') }}
      </div>

      <button
        type="button"
        class="hx-row hx-row--clickable manage-all-row"
        @click="navStore.navigateTo('apps')"
      >
        <span class="manage-all-text">{{ t('home.view_all_apps') }}</span>
        <ChevronRight :size="18" class="hx-row-trail" />
      </button>
    </section>

    <!-- Boot-Guard Single Clean Row -->
    <div class="hx-section-label">{{ t('home.protection_section') }}</div>
    <section class="hx-group">
      <div class="hx-row">
        <div class="hx-row-icon" :class="ssaidStore.bootGuardEnabled ? 'hx-row-icon--success' : ''">
          <ShieldCheck :size="20" />
        </div>
        <div class="hx-row-body">
          <span class="hx-row-title">{{ t('home.boot_guard_title') }}</span>
          <span class="hx-row-sub">{{ t('home.boot_guard_sub') }}</span>
        </div>
        <M3Switch
          :model-value="ssaidStore.bootGuardEnabled"
          aria-label="Toggle Boot-Guard"
          @change="handleToggleBootGuard"
        />
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { ChevronRight, Globe, ShieldAlert, ShieldCheck, Smartphone } from '@lucide/vue'
import M3Switch from '../components/m3/M3Switch.vue'
import { useConfigStore } from '../stores/config'
import { useAppsStore } from '../stores/apps'
import { useSsaidStore } from '../stores/ssaid'
import { useNavigationStore } from '../stores/navigation'
import { evaluateDeviceSafety } from '../utils/propSafety'
import { showToast } from '../utils/toast'
import { useI18n } from '../utils/i18n'

const { t } = useI18n()
const configStore = useConfigStore()
const appsStore = useAppsStore()
const ssaidStore = useSsaidStore()
const navStore = useNavigationStore()

onMounted(() => {
  if (!ssaidStore.loaded) {
    ssaidStore.refresh().catch(() => {})
  }
})

const activeModeSummary = computed(() => {
  const count = configStore.configuredAppCount
  if (configStore.isGlobalEnabled) {
    return count > 0 ? t('home.mode_global_and_per_app', { count }) : t('home.mode_global_only')
  }
  return count > 0 ? t('home.mode_per_app_only', { count }) : t('home.mode_idle')
})

const globalSubtitle = computed(() => {
  if (!configStore.isGlobalEnabled) return t('home.global_off_sub')
  const device = configStore.getGlobalDeviceSummary()
  if (!device) return t('home.global_on_empty')
  const g = configStore.globalConfig
  const parts = [device]
  const country = g.custom_props?.['gsm.sim.operator.iso-country']?.toUpperCase()
  const carrier = g.custom_props?.['gsm.sim.operator.alpha']
  if (carrier || country) parts.push([carrier, country].filter(Boolean).join(' '))
  if ((g.exclude_packages?.length || 0) > 0) {
    parts.push(`${g.exclude_packages?.length} excluded`)
  }
  return parts.join(' · ')
})

const safetyIssueCount = computed(() => {
  let count = 0
  if (configStore.isGlobalEnabled) {
    count += evaluateDeviceSafety(configStore.globalConfig).findings.length
  }
  for (const app of configStore.getApps()) {
    count += evaluateDeviceSafety(app).findings.length
  }
  for (const tpl of Object.values(configStore.getTemplates())) {
    count += evaluateDeviceSafety(tpl).findings.length
  }
  return count
})

const ssaidPackageSet = computed(() => new Set(ssaidStore.targets.map((item) => item.package)))

const activeOverrides = computed(() => {
  return configStore.configuredPackages.slice(0, 5).map((pkg) => {
    const bare = pkg.split('@')[0]
    const appMeta = appsStore.installedApps.find(
      (a) => a.packageName === pkg || a.packageName === bare
    )
    const eff = configStore.getEffectiveDeviceForApp(pkg)
    const parts = [eff.label || 'Custom']
    if (eff.country) parts.push(eff.country)
    if (ssaidPackageSet.value.has(bare)) parts.push('SSAID')
    return {
      packageName: pkg,
      appName: appMeta?.appName || bare,
      summary: parts.join(' · '),
    }
  })
})

async function handleToggleGlobal(enabled: boolean) {
  if (enabled && !configStore.getGlobalDeviceSummary()) {
    navStore.requestOpenGlobal()
    return
  }
  await configStore.setGlobalEnabled(enabled)
  showToast(enabled ? 'Global spoofing enabled' : 'Switched to Per-App Only mode')
}

async function handleToggleBootGuard(enabled: boolean) {
  await ssaidStore.setBootGuard(enabled)
  showToast(enabled ? 'Boot-Guard armed' : 'Boot-Guard paused')
}

async function handleResumeNormal() {
  await ssaidStore.clearSafeMode()
  showToast('Safe Mode cleared', 'success')
}
</script>

<style scoped>
.version-label {
  font-size: 12px;
  color: var(--md-on-surface-muted);
}

.hero-banner {
  border-radius: var(--r-xl);
  padding: 20px;
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.hero-banner--error {
  background: var(--md-error-container);
  color: var(--md-on-error-container);
}

.hero-top {
  display: flex;
  align-items: center;
  gap: 14px;
}

.hero-icon {
  width: 48px;
  height: 48px;
  border-radius: 16px;
  background: rgba(255, 255, 255, 0.24);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

:root.dark .hero-icon {
  background: rgba(0, 0, 0, 0.24);
}

.hero-text {
  min-width: 0;
}

.hero-title {
  margin: 0;
  font-size: 20px;
  font-weight: 700;
  letter-spacing: -0.02em;
  line-height: 1.2;
}

.hero-sub {
  margin: 3px 0 0;
  font-size: 13px;
  opacity: 0.88;
}

.hero-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}

.metric-strip {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
}

.metric-tile {
  padding: 14px 12px;
  border-radius: var(--r-md);
  background: var(--md-surface-container-low);
  border: 1px solid var(--md-outline-variant);
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 2px;
  text-align: left;
  transition: background 150ms ease;
}

.metric-tile:active {
  background: var(--md-surface-container-high);
}

.metric-value {
  font-size: 22px;
  font-weight: 700;
  color: var(--md-on-surface);
  line-height: 1.15;
}

.metric-warn {
  color: var(--md-warning);
}

.metric-label {
  font-size: 12px;
  font-weight: 500;
  color: var(--md-on-surface-muted);
}

.empty-row {
  padding: 18px 16px;
  font-size: 13px;
  color: var(--md-on-surface-muted);
}

.manage-all-row {
  justify-content: space-between;
  min-height: 50px;
}

.manage-all-text {
  font-size: 14px;
  font-weight: 600;
  color: var(--md-primary);
}
</style>
