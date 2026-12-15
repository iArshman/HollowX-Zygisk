<!--
  SPDX-License-Identifier: GPL-3.0-or-later
  Copyright (c) 2025-2026 Seyud
  Device Faker: https://github.com/Seyud/device_faker
-->
<template>
  <div class="status-page">
    <!-- Material 3 Expressive Hero Overview Card -->
    <section class="m3-card hero-card m3-stagger-1">
      <div class="hero-top">
        <div class="hero-emblem">
          <Shield :size="26" />
        </div>
        <div class="hero-copy">
          <h1 class="hero-title">HollowX</h1>
          <div class="hero-meta">
            <span class="mono-tabular">{{ moduleVersionDisplay }}</span>
            <span v-if="moduleVersionBuild" aria-hidden="true">·</span>
            <span v-if="moduleVersionBuild" class="mono-tabular">{{ moduleVersionBuild }}</span>
            <span aria-hidden="true">·</span>
            <span>{{ t('status.hero.engine_label') }}</span>
          </div>
        </div>
      </div>

      <div class="hero-summary-row">
        <span>
          {{
            ssaidStore.safeMode
              ? t('identity.boot_guard.state_safe_mode')
              : ssaidStore.bootGuardEnabled
                ? t('identity.boot_guard.state_armed')
                : t('identity.boot_guard.state_off')
          }}
        </span>
        <span aria-hidden="true">·</span>
        <span>
          {{
            safetyIssueCount === 0
              ? t('status.hero.safety_clean')
              : t('status.hero.safety_issues', { count: safetyIssueCount })
          }}
        </span>
      </div>

      <div class="quick-actions">
        <button class="m3-filled-btn" type="button" @click="vaultDialogVisible = true">
          <Sparkles :size="18" />
          {{ t('status.quick.offline_vault') }}
        </button>
        <button class="m3-tonal-btn" type="button" @click="jumpToPage('identity')">
          <Fingerprint :size="18" />
          {{ t('status.quick.manage_ssaid') }}
        </button>
        <button class="m3-outlined-btn" type="button" @click="jumpToPage('apps')">
          <Smartphone :size="18" />
          {{ t('status.quick.configure_apps') }}
        </button>
      </div>
    </section>

    <!-- Material 3 Tonal Metrics Grid -->
    <section class="m3-card status-card m3-stagger-2">
      <h2 class="card-title">{{ t('status.items.module_status') }}</h2>
      <div class="status-grid">
        <button type="button" class="status-item clickable" @click="jumpToPage('apps')">
          <div class="status-icon tonal-primary">
            <Smartphone :size="22" />
          </div>
          <div class="status-info">
            <span class="status-label">{{ t('status.items.impersonated_apps_count') }}</span>
            <span class="status-value mono-tabular">{{ deviceFakerCountDisplay }}</span>
          </div>
        </button>

        <button type="button" class="status-item clickable" @click="jumpToPage('templates')">
          <div class="status-icon tonal-secondary">
            <FileText :size="22" />
          </div>
          <div class="status-info">
            <span class="status-label">{{ t('status.items.templates_count') }}</span>
            <span class="status-value mono-tabular">{{ templateCountDisplay }}</span>
          </div>
        </button>

        <button type="button" class="status-item clickable" @click="jumpToPage('identity')">
          <div class="status-icon tonal-tertiary">
            <KeyRound :size="22" />
          </div>
          <div class="status-info">
            <span class="status-label">{{ t('status.items.ssaid_targets_count') }}</span>
            <span class="status-value mono-tabular">{{ ssaidStore.targetCount }}</span>
          </div>
        </button>

        <button type="button" class="status-item clickable" @click="jumpToPage('identity')">
          <div class="status-icon" :class="safetyIssueCount > 0 ? 'tonal-warn' : 'tonal-success'">
            <ShieldAlert v-if="safetyIssueCount > 0" :size="22" />
            <ShieldCheck v-else :size="22" />
          </div>
          <div class="status-info">
            <span class="status-label">{{ t('status.items.safety_audit') }}</span>
            <span class="status-value mono-tabular">
              {{ safetyIssueCount === 0 ? t('status.items.safety_ok') : safetyIssueCount }}
            </span>
          </div>
        </button>
      </div>
    </section>

    <!-- Community & Credits -->
    <section class="m3-card status-card m3-stagger-3">
      <div class="community-grid">
        <button type="button" class="status-item clickable" @click="followDialogVisible = true">
          <div class="status-icon tonal-secondary">
            <HeartHandshake :size="22" />
          </div>
          <div class="status-info">
            <span class="status-label">{{ t('status.follow.title') }}</span>
            <span class="status-value-sm">{{ t('status.follow.action') }}</span>
            <span class="status-sub">{{ t('status.follow.channels') }}</span>
          </div>
        </button>

        <button
          type="button"
          class="status-item clickable"
          @click="translatorsDialogVisible = true"
        >
          <div class="status-icon tonal-secondary">
            <Languages :size="22" />
          </div>
          <div class="status-info">
            <span class="status-label">{{ t('status.translators.title') }}</span>
            <span class="status-value-sm">{{ t('status.translators.action') }}</span>
          </div>
        </button>
      </div>
    </section>

    <FollowDialog v-if="followDialogVisible" v-model="followDialogVisible" />
    <TranslatorsDialog v-if="translatorsDialogVisible" v-model="translatorsDialogVisible" />
    <OfflinePresetDialog v-if="vaultDialogVisible" v-model="vaultDialogVisible" />
  </div>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, onActivated, ref } from 'vue'
import {
  FileText,
  Fingerprint,
  HeartHandshake,
  KeyRound,
  Languages,
  Shield,
  ShieldAlert,
  ShieldCheck,
  Smartphone,
  Sparkles,
} from '@lucide/vue'
import { useConfigStore } from '../stores/config'
import { useNavigationStore, type PageId } from '../stores/navigation'
import { useSsaidStore } from '../stores/ssaid'
import { useI18n } from '../utils/i18n'
import { evaluateDeviceSafety } from '../utils/propSafety'

const FollowDialog = defineAsyncComponent(() => import('../components/status/FollowDialog.vue'))
const TranslatorsDialog = defineAsyncComponent(
  () => import('../components/status/TranslatorsDialog.vue')
)
const OfflinePresetDialog = defineAsyncComponent(
  () => import('../components/templates/OfflinePresetDialog.vue')
)

const configStore = useConfigStore()
const navigationStore = useNavigationStore()
const ssaidStore = useSsaidStore()
const { t } = useI18n()

const followDialogVisible = ref(false)
const translatorsDialogVisible = ref(false)
const vaultDialogVisible = ref(false)

const moduleVersion = computed(() => configStore.moduleVersion)
const configReady = computed(() => configStore.configReady)
const moduleMetaReady = computed(() => configStore.moduleMetaReady)

const moduleVersionMain = computed(() => {
  const v = moduleVersion.value
  const idx = v.indexOf('(')
  return idx > 0 ? v.substring(0, idx).trim() : v
})

const moduleVersionDisplay = computed(() =>
  moduleMetaReady.value && moduleVersionMain.value ? moduleVersionMain.value : '--'
)

const moduleVersionBuild = computed(() => {
  if (!moduleMetaReady.value) return ''
  const v = moduleVersion.value
  const match = v.match(/\((.+)\)/)
  return match ? match[1] : ''
})

const deviceFakerCountDisplay = computed(() =>
  configReady.value ? String(configStore.deviceFakerCount) : '--'
)

const templateCountDisplay = computed(() =>
  configReady.value ? String(configStore.templateCount) : '--'
)

const safetyIssueCount = computed(() => {
  let count = 0
  const templates = configStore.config.templates || {}
  for (const tpl of Object.values(templates)) {
    count += evaluateDeviceSafety(tpl).findings.length
  }
  const apps = configStore.config.apps || []
  for (const appCfg of apps) {
    count += evaluateDeviceSafety(appCfg).findings.length
  }
  return count
})

function jumpToPage(pageId: PageId) {
  navigationStore.setCurrentPage(pageId)
  window.dispatchEvent(new window.CustomEvent('df-navigate-page', { detail: pageId }))
}

onActivated(() => {
  if (!ssaidStore.loaded) {
    void ssaidStore.refresh()
  }
})
</script>

<style scoped>
.status-page {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  width: 100%;
  max-width: var(--content-max-width, 64rem);
  margin-inline: auto;
}

.hero-card,
.status-card {
  padding: 1.375rem;
}

.hero-top {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.hero-emblem {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 52px;
  height: 52px;
  border-radius: 16px;
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
  flex-shrink: 0;
}

.hero-copy {
  min-width: 0;
  flex: 1;
}

.hero-title {
  font-size: 1.375rem;
  font-weight: 700;
  color: var(--text);
  line-height: 1.25;
  text-wrap: balance;
}

.hero-meta,
.hero-summary-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.45rem;
  font-size: 0.8125rem;
  color: var(--text-secondary);
}

.hero-meta {
  margin-top: 0.25rem;
}

.hero-summary-row {
  margin-top: 0.875rem;
  padding-top: 0.875rem;
  border-top: 1px solid var(--border);
}

.quick-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.625rem;
  margin-top: 1rem;
}

.card-title {
  font-size: 1rem;
  font-weight: 600;
  margin-bottom: 1rem;
  color: var(--text);
}

.status-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.75rem;
}

@media (min-width: 820px) {
  .status-grid {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
}

.community-grid {
  display: grid;
  grid-template-columns: 1fr;
  gap: 0.75rem;
}

@media (min-width: 680px) {
  .community-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.status-item {
  display: flex;
  align-items: center;
  gap: 0.875rem;
  padding: 0.9375rem 1rem;
  background: var(--surface-muted);
  border: 1px solid transparent;
  border-radius: var(--radius-md);
  text-align: left;
  width: 100%;
  cursor: pointer;
  transition:
    transform var(--md-duration-short) var(--md-ease-emphasized),
    background-color var(--md-duration-short) ease,
    border-color var(--md-duration-short) ease;
}

.status-item:hover {
  border-color: var(--border);
}

.status-item:active {
  transform: scale(0.975);
}

.status-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 44px;
  height: 44px;
  border-radius: 14px;
  flex-shrink: 0;
}

.tonal-primary {
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
}

.tonal-secondary {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
}

.tonal-tertiary {
  background: var(--md-tertiary-container);
  color: var(--md-on-tertiary-container);
}

.tonal-success {
  background: var(--success-container);
  color: var(--on-success-container);
}

.tonal-warn {
  background: var(--warning-container);
  color: var(--on-warning-container);
}

.status-info {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.status-label {
  font-size: 0.75rem;
  color: var(--text-secondary);
}

.status-value {
  font-size: 1.25rem;
  font-weight: 700;
  color: var(--text);
  margin-top: 0.1rem;
}

.status-value-sm {
  font-size: 0.9375rem;
  font-weight: 600;
  color: var(--text);
  margin-top: 0.1rem;
}

.status-sub {
  font-size: 0.75rem;
  color: var(--text-secondary);
  margin-top: 0.15rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
