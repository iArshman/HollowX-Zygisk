<!--
  SPDX-License-Identifier: GPL-3.0-or-later
  Copyright (c) 2025-2026 Seyud
  Device Faker: https://github.com/Seyud/device_faker
-->
<template>
  <div class="identity-page">
    <!-- Hero Header -->
    <section class="m3-card identity-hero m3-stagger-1">
      <div class="hero-row">
        <div class="hero-icon">
          <Fingerprint :size="24" />
        </div>
        <div class="hero-copy">
          <h2 class="hero-title">{{ t('identity.title') }}</h2>
          <p class="hero-sub">{{ t('identity.subtitle') }}</p>
        </div>
        <button
          class="m3-outlined-btn icon-only-btn"
          :aria-label="t('identity.actions.refresh')"
          @click="handleRefresh"
        >
          <RefreshCw :size="18" :class="{ spinning: ssaidStore.loading }" />
        </button>
      </div>

      <div class="hero-meta">
        <span>{{
          ssaidStore.abxSupported ? t('identity.meta.abx_ready') : t('identity.meta.xml_only')
        }}</span>
        <span aria-hidden="true">·</span>
        <span>{{ t('identity.meta.targets', { count: ssaidStore.targetCount }) }}</span>
        <span aria-hidden="true">·</span>
        <span>{{ t('identity.meta.applied', { count: ssaidStore.appliedCount }) }}</span>
      </div>

      <div v-if="ssaidStore.pendingReboot" class="reboot-notice">
        <RotateCcw :size="16" />
        <span>{{ t('identity.notices.reboot_required') }}</span>
      </div>
    </section>

    <!-- Boot-Guard Recovery Card -->
    <section class="m3-card section-card m3-stagger-2">
      <div class="section-head">
        <div class="section-title-group">
          <div class="tonal-icon">
            <ShieldCheck :size="20" />
          </div>
          <div>
            <h3 class="section-title">{{ t('identity.boot_guard.title') }}</h3>
            <p class="section-desc">{{ t('identity.boot_guard.desc') }}</p>
          </div>
        </div>
        <el-switch :model-value="ssaidStore.bootGuardEnabled" @change="handleToggleBootGuard" />
      </div>

      <div class="guard-meta-row">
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
        <span class="mono-tabular">
          {{ t('identity.boot_guard.attempts', { count: ssaidStore.bootAttempts }) }}
        </span>
        <span aria-hidden="true">·</span>
        <span>
          {{
            ssaidStore.bootGuardReady
              ? t('identity.boot_guard.watcher_ready')
              : t('identity.boot_guard.watcher_pending')
          }}
        </span>
      </div>

      <div v-if="ssaidStore.safeMode" class="safe-mode-bar">
        <div class="safe-mode-text">
          <ShieldAlert :size="18" />
          <span>{{ t('identity.boot_guard.safe_mode_banner') }}</span>
        </div>
        <button class="m3-filled-btn compact-btn" @click="handleClearSafeMode">
          {{ t('identity.boot_guard.btn_resume') }}
        </button>
      </div>
    </section>

    <!-- Per-App Android ID (SSAID) Manager -->
    <section class="m3-card section-card m3-stagger-2">
      <div class="section-head">
        <div class="section-title-group">
          <div class="tonal-icon">
            <KeyRound :size="20" />
          </div>
          <div>
            <h3 class="section-title">{{ t('identity.ssaid.title') }}</h3>
            <p class="section-desc">{{ t('identity.ssaid.desc') }}</p>
          </div>
        </div>
        <el-switch :model-value="ssaidStore.enabled" @change="handleToggleSsaid" />
      </div>

      <div class="ssaid-editor">
        <div class="editor-grid">
          <div class="field-block">
            <label class="field-label" for="ssaid-pkg-input">{{
              t('identity.ssaid.pkg_label')
            }}</label>
            <el-select
              id="ssaid-pkg-input"
              v-model="selectedPackage"
              filterable
              allow-create
              default-first-option
              clearable
              :placeholder="t('identity.ssaid.pkg_placeholder')"
              class="full-width"
            >
              <el-option
                v-for="app in appChoices"
                :key="app.packageName"
                :label="`${app.appName} (${app.packageName})`"
                :value="app.packageName"
              />
            </el-select>
          </div>

          <div class="field-block">
            <label class="field-label" for="ssaid-hex-input">{{
              t('identity.ssaid.hex_label')
            }}</label>
            <div class="hex-input-row">
              <el-input
                id="ssaid-hex-input"
                v-model="ssaidHex"
                maxlength="16"
                :placeholder="t('identity.ssaid.hex_placeholder')"
                class="mono-tabular"
              />
              <button class="m3-tonal-btn compact-btn" type="button" @click="fillRandomHex">
                <Shuffle :size="16" />
                {{ t('identity.ssaid.btn_random') }}
              </button>
            </div>
          </div>
        </div>

        <div class="editor-actions">
          <button
            class="m3-filled-btn"
            type="button"
            :disabled="!canSaveTarget"
            @click="handleSaveTarget"
          >
            <Plus :size="18" />
            {{ t('identity.ssaid.btn_save') }}
          </button>
          <button
            v-if="ssaidStore.targets.length > 0 || ssaidStore.appliedCount > 0"
            class="m3-outlined-btn"
            type="button"
            @click="handleRestoreAll"
          >
            <RotateCcw :size="16" />
            {{ t('identity.ssaid.btn_restore_all') }}
          </button>
        </div>
      </div>

      <div v-if="ssaidStore.targets.length === 0" class="empty-targets">
        <p>{{ t('identity.ssaid.empty') }}</p>
      </div>

      <TransitionGroup v-else name="m3-list" tag="div" class="targets-list">
        <div v-for="item in ssaidStore.targets" :key="item.package" class="target-row">
          <div class="target-info">
            <span class="target-app-name">{{ resolveAppName(item.package) }}</span>
            <span class="target-meta mono-tabular"> {{ item.package }} · {{ item.ssaid }} </span>
          </div>
          <div class="target-actions">
            <button
              class="m3-outlined-btn icon-only-btn"
              type="button"
              :title="t('identity.ssaid.btn_rotate')"
              @click="handleRotate(item.package)"
            >
              <Shuffle :size="16" />
            </button>
            <button
              class="m3-outlined-btn icon-only-btn danger-btn"
              type="button"
              :title="t('common.delete')"
              @click="handleRemove(item.package)"
            >
              <Trash2 :size="16" />
            </button>
          </div>
        </div>
      </TransitionGroup>
    </section>

    <!-- Per-App Carrier, SIM, Timezone & Locale (Guise Catalog · Zero-LSPosed COW) -->
    <CarrierRegionCard />

    <!-- Prop Safety Auditor -->
    <section class="m3-card section-card m3-stagger-3">
      <div class="section-head">
        <div class="section-title-group">
          <div class="tonal-icon" :class="{ 'tonal-icon--warn': safetySummary.totalIssues > 0 }">
            <ShieldAlert v-if="safetySummary.totalIssues > 0" :size="20" />
            <ShieldCheck v-else :size="20" />
          </div>
          <div>
            <h3 class="section-title">{{ t('identity.safety.title') }}</h3>
            <p class="section-desc">
              {{
                safetySummary.totalIssues === 0
                  ? t('identity.safety.all_clean')
                  : t('identity.safety.issues_found', { count: safetySummary.totalIssues })
              }}
            </p>
          </div>
        </div>
      </div>

      <div v-if="safetySummary.entries.length > 0" class="safety-list">
        <div v-for="entry in safetySummary.entries" :key="entry.key" class="safety-row">
          <div class="safety-row-head">
            <span class="safety-source">{{ entry.label }}</span>
            <span class="safety-level" :class="`safety-level--${entry.level}`">
              {{
                entry.level === 'risky' ? t('identity.safety.risky') : t('identity.safety.caution')
              }}
            </span>
          </div>
          <ul class="safety-findings">
            <li v-for="finding in entry.findings" :key="finding.id">
              <code class="mono-tabular">{{ finding.field }}</code> — {{ finding.message }}
            </li>
          </ul>
        </div>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onActivated, onMounted, ref } from 'vue'
import {
  Fingerprint,
  KeyRound,
  Plus,
  RefreshCw,
  RotateCcw,
  ShieldAlert,
  ShieldCheck,
  Shuffle,
  Trash2,
} from '@lucide/vue'
import { toast } from 'kernelsu-alt'
import CarrierRegionCard from '../components/identity/CarrierRegionCard.vue'
import { useAppsStore } from '../stores/apps'
import { useConfigStore } from '../stores/config'
import { useSsaidStore } from '../stores/ssaid'
import { useI18n } from '../utils/i18n'
import { generateRandomSsaid, isValidSsaid } from '../utils/offlinePresets'
import { evaluateDeviceSafety, type SafetyFinding, type SafetyLevel } from '../utils/propSafety'

const ssaidStore = useSsaidStore()
const appsStore = useAppsStore()
const configStore = useConfigStore()
const { t } = useI18n()

const selectedPackage = ref('')
const ssaidHex = ref(generateRandomSsaid())

const appChoices = computed(() => {
  return appsStore.installedApps.slice(0, 200)
})

const appNameByPkg = computed(() => {
  const map = new Map<string, string>()
  for (const app of appsStore.installedApps) {
    map.set(app.packageName, app.appName)
  }
  return map
})

const canSaveTarget = computed(() => {
  return selectedPackage.value.trim().includes('.') && isValidSsaid(ssaidHex.value)
})

interface SafetyAuditEntry {
  key: string
  label: string
  level: SafetyLevel
  findings: SafetyFinding[]
}

const safetySummary = computed(() => {
  const entries: SafetyAuditEntry[] = []
  const templates = configStore.config.templates || {}
  for (const [name, tpl] of Object.entries(templates)) {
    const report = evaluateDeviceSafety(tpl)
    if (report.findings.length > 0) {
      entries.push({
        key: `tpl:${name}`,
        label: `Template · ${name}`,
        level: report.level,
        findings: report.findings,
      })
    }
  }
  const apps = configStore.config.apps || []
  for (const appCfg of apps) {
    const report = evaluateDeviceSafety(appCfg)
    if (report.findings.length > 0) {
      entries.push({
        key: `app:${appCfg.package}`,
        label: `App · ${appCfg.package}`,
        level: report.level,
        findings: report.findings,
      })
    }
  }
  const totalIssues = entries.reduce((sum, e) => sum + e.findings.length, 0)
  return { entries, totalIssues }
})

function resolveAppName(pkg: string): string {
  return appNameByPkg.value.get(pkg) || pkg
}

function fillRandomHex() {
  ssaidHex.value = generateRandomSsaid()
}

async function handleRefresh() {
  await ssaidStore.refresh()
  toast(t('identity.messages.refreshed'))
}

async function handleToggleSsaid(val: string | number | boolean) {
  try {
    await ssaidStore.setEnabled(Boolean(val))
    toast(val ? t('identity.messages.ssaid_enabled') : t('identity.messages.ssaid_disabled'))
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  }
}

async function handleToggleBootGuard(val: string | number | boolean) {
  try {
    await ssaidStore.setBootGuard(Boolean(val))
    toast(val ? t('identity.messages.boot_guard_on') : t('identity.messages.boot_guard_off'))
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  }
}

async function handleClearSafeMode() {
  try {
    await ssaidStore.clearSafeMode()
    toast(t('identity.messages.safe_mode_cleared'))
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  }
}

async function handleSaveTarget() {
  if (!canSaveTarget.value) return
  try {
    await ssaidStore.setTarget(selectedPackage.value, ssaidHex.value)
    toast(t('identity.messages.target_saved'))
    selectedPackage.value = ''
    ssaidHex.value = generateRandomSsaid()
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  }
}

async function handleRotate(pkg: string) {
  try {
    await ssaidStore.randomizeTarget(pkg)
    toast(t('identity.messages.target_rotated'))
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  }
}

async function handleRemove(pkg: string) {
  try {
    await ssaidStore.removeTarget(pkg)
    toast(t('identity.messages.target_removed'))
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  }
}

async function handleRestoreAll() {
  try {
    await ssaidStore.restoreAll()
    toast(t('identity.messages.restored_all'))
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  }
}

onMounted(() => {
  if (!ssaidStore.loaded) {
    void ssaidStore.refresh()
  }
  void appsStore.ensureUserAppsLoaded()
})

onActivated(() => {
  if (!ssaidStore.loaded) {
    void ssaidStore.refresh()
  }
})
</script>

<style scoped>
.identity-page {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  width: 100%;
  max-width: var(--content-max-width, 64rem);
  margin-inline: auto;
}

.identity-hero,
.section-card {
  padding: 1.25rem 1.375rem;
}

.hero-row {
  display: flex;
  align-items: center;
  gap: 0.875rem;
}

.hero-icon,
.tonal-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 44px;
  height: 44px;
  border-radius: 14px;
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
  flex-shrink: 0;
}

.tonal-icon--warn {
  background: var(--warning-container);
  color: var(--on-warning-container);
}

.hero-copy {
  flex: 1;
  min-width: 0;
}

.hero-title {
  font-size: 1.25rem;
  font-weight: 700;
  color: var(--text);
  line-height: 1.3;
}

.hero-sub {
  font-size: 0.875rem;
  color: var(--text-secondary);
  margin-top: 0.15rem;
}

.hero-meta,
.guard-meta-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  margin-top: 0.875rem;
  padding-top: 0.75rem;
  border-top: 1px solid var(--border);
  font-size: 0.8125rem;
  color: var(--text-secondary);
}

.reboot-notice {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  margin-top: 0.875rem;
  padding: 0.75rem 1rem;
  border-radius: var(--radius-md);
  background: var(--warning-container);
  color: var(--on-warning-container);
  font-size: 0.8125rem;
  font-weight: 500;
}

.section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}

.section-title-group {
  display: flex;
  align-items: center;
  gap: 0.875rem;
  min-width: 0;
}

.section-title {
  font-size: 1rem;
  font-weight: 600;
  color: var(--text);
}

.section-desc {
  font-size: 0.8125rem;
  color: var(--text-secondary);
  margin-top: 0.15rem;
  line-height: 1.45;
}

.safe-mode-bar {
  margin-top: 0.875rem;
  padding: 0.875rem 1rem;
  border-radius: var(--radius-md);
  background: var(--danger-container);
  color: var(--on-danger-container);
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}

.safe-mode-text {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  font-size: 0.875rem;
  font-weight: 500;
}

.ssaid-editor {
  margin-top: 1rem;
  padding-top: 1rem;
  border-top: 1px solid var(--border);
  display: flex;
  flex-direction: column;
  gap: 0.875rem;
}

.editor-grid {
  display: grid;
  grid-template-columns: 1fr;
  gap: 0.875rem;
}

@media (min-width: 720px) {
  .editor-grid {
    grid-template-columns: 1fr 1fr;
  }
}

.field-block {
  display: flex;
  flex-direction: column;
  gap: 0.375rem;
}

.field-label {
  font-size: 0.8125rem;
  font-weight: 600;
  color: var(--text-secondary);
}

.full-width {
  width: 100%;
}

.hex-input-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.editor-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.625rem;
}

.editor-actions button:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.compact-btn {
  min-height: 40px;
  padding: 0 0.875rem;
  font-size: 0.8125rem;
}

.icon-only-btn {
  min-width: 44px;
  min-height: 44px;
  padding: 0;
}

.danger-btn {
  color: var(--danger);
}

.empty-targets {
  margin-top: 1rem;
  padding: 1.25rem;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
  text-align: center;
  font-size: 0.875rem;
  color: var(--text-secondary);
}

.targets-list {
  margin-top: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.625rem;
}

.target-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 0.75rem 0.875rem;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
  transition: transform var(--md-duration-short) var(--md-ease-emphasized);
}

.target-info {
  display: flex;
  flex-direction: column;
  min-width: 0;
  flex: 1;
}

.target-app-name {
  font-size: 0.9375rem;
  font-weight: 600;
  color: var(--text);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.target-meta {
  font-size: 0.75rem;
  color: var(--text-secondary);
  margin-top: 0.15rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.target-actions {
  display: flex;
  align-items: center;
  gap: 0.375rem;
  flex-shrink: 0;
}

.safety-list {
  margin-top: 0.875rem;
  display: flex;
  flex-direction: column;
  gap: 0.625rem;
}

.safety-row {
  padding: 0.875rem 1rem;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
}

.safety-row-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  margin-bottom: 0.375rem;
}

.safety-source {
  font-size: 0.875rem;
  font-weight: 600;
  color: var(--text);
}

.safety-level {
  font-size: 0.75rem;
  font-weight: 600;
}

.safety-level--risky {
  color: var(--danger);
}

.safety-level--caution {
  color: var(--warning);
}

.safety-findings {
  margin: 0;
  padding-left: 1.125rem;
  font-size: 0.8125rem;
  color: var(--text-secondary);
  line-height: 1.5;
}

.spinning {
  animation: spinOnce 0.8s linear infinite;
}

@keyframes spinOnce {
  to {
    transform: rotate(360deg);
  }
}

.m3-list-enter-active,
.m3-list-leave-active {
  transition:
    opacity 220ms var(--md-ease-emphasized),
    transform 220ms var(--md-ease-emphasized);
}

.m3-list-enter-from,
.m3-list-leave-to {
  opacity: 0;
  transform: translateY(8px);
}
</style>
