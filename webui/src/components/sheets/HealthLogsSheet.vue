<template>
  <M3Sheet
    :model-value="modelValue"
    title="Protection &amp; Activity"
    subtitle="Auto-Recovery, profile safety check &amp; logs"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <!-- 0. Config Health Warning -->
    <article v-if="configStore.configHealthError" class="hl-card hl-card--error">
      <div class="hl-head">
        <div class="hl-title-wrap">
          <M3ShapeBadge shape="sunny" :size="42" bg="var(--md-error)" fg="var(--md-on-error)">
            <span
              class="material-symbols-outlined is-filled"
              style="font-size: 20px"
              aria-hidden="true"
            >
              error
            </span>
          </M3ShapeBadge>
          <div>
            <h3 class="t-title-md hl-title">Configuration Problem</h3>
            <p class="t-body-sm hl-sub">{{ configStore.configHealthError }}</p>
          </div>
        </div>
      </div>
      <div class="m3-connected-group hl-log-actions">
        <button
          type="button"
          class="m3-conn-btn st-pill-btn st-pill-btn--primary"
          :disabled="repairingConfig"
          @click="onRepairConfig"
        >
          {{ repairingConfig ? 'Restoring...' : 'Restore Clean Defaults' }}
        </button>
        <button
          type="button"
          class="m3-conn-btn st-pill-btn st-pill-btn--surface"
          :disabled="repairingConfig"
          @click="onRetryLoadConfig"
        >
          Retry
        </button>
      </div>
    </article>

    <!-- 1. Auto-Recovery Status -->
    <article class="hl-card">
      <div class="hl-head">
        <div class="hl-title-wrap">
          <M3ShapeBadge
            :shape="ssaidStore.safeMode ? 'sunny' : 'cookie9'"
            :size="44"
            :bg="ssaidStore.safeMode ? 'var(--md-warning)' : 'var(--md-success-container)'"
            :fg="ssaidStore.safeMode ? 'var(--md-on-warning)' : 'var(--md-on-success-container)'"
            animated
          >
            <span
              class="material-symbols-outlined is-filled"
              style="font-size: 20px"
              aria-hidden="true"
            >
              {{ ssaidStore.safeMode ? 'shield_question' : 'verified_user' }}
            </span>
          </M3ShapeBadge>
          <div>
            <h3 class="t-title-md hl-title">Auto-Recovery Protection</h3>
            <p class="t-body-sm hl-sub">
              {{
                ssaidStore.safeMode
                  ? 'Safe Mode active — all phone disguise & stealth features are paused'
                  : 'Monitors phone startup and pauses changes automatically if a boot issue occurs'
              }}
            </p>
          </div>
        </div>
        <M3Switch
          size="md"
          aria-label="Auto-Recovery Protection"
          :model-value="ssaidStore.bootGuardEnabled"
          @update:model-value="onToggleBootGuard"
        />
      </div>

      <div v-if="ssaidStore.lastError" class="hl-banner hl-banner--warn">
        <span class="t-body-sm">
          Could not read Boot-Guard status: {{ ssaidStore.lastError }}
        </span>
      </div>

      <div v-if="ssaidStore.safeMode" class="hl-banner hl-banner--warn">
        <span class="t-body-sm">
          HollowX paused protection after {{ ssaidStore.bootAttempts }} incomplete startup(s).
        </span>
        <button type="button" class="st-pill-btn st-pill-btn--primary" @click="onResumeSafeMode">
          Resume
        </button>
      </div>

      <div class="hl-metrics">
        <div class="hl-metric">
          <span class="t-body-sm hl-sub">ID Storage</span>
          <span class="t-mono-md hl-val">
            {{ ssaidStore.abxSupported ? 'Modern Ready' : 'Standard' }}
          </span>
        </div>
        <div class="hl-metric">
          <span class="t-body-sm hl-sub">Private App IDs</span>
          <span class="t-mono-md hl-val tabular">
            {{ ssaidStore.targetCount }} set • {{ ssaidStore.appliedCount }} active
          </span>
        </div>
      </div>
    </article>

    <!-- 2. Profile Safety Check -->
    <article class="hl-card">
      <div class="hl-head">
        <h3 class="t-title-md hl-title">Profile Safety Check</h3>
        <span
          class="hl-badge t-label-md"
          :class="auditItems.length === 0 ? 'hl-badge--ok' : 'hl-badge--warn'"
        >
          {{ auditItems.length === 0 ? 'All Good' : `${auditItems.length} Notice(s)` }}
        </span>
      </div>
      <p v-if="auditItems.length === 0" class="t-body-sm hl-sub">
        All your profiles and app settings look clean with no compatibility warnings.
      </p>
      <div v-else class="audit-list">
        <div
          v-for="item in auditItems"
          :key="item.key"
          class="audit-row"
          :class="item.level === 'risky' ? 'audit-row--risky' : 'audit-row--caution'"
        >
          <div class="audit-row-head">
            <span class="t-title-sm">{{ item.scope }}</span>
            <span class="t-mono-sm">{{ item.field }}</span>
          </div>
          <p class="t-body-sm audit-msg">{{ item.message }}</p>
        </div>
      </div>
    </article>

    <!-- 3. Activity Logs -->
    <article class="hl-card">
      <div class="hl-head">
        <h3 class="t-title-md hl-title">Activity Logs</h3>
        <div class="m3-connected-group hl-log-actions">
          <button
            type="button"
            class="m3-conn-btn st-pill-btn st-pill-btn--error-text"
            :disabled="logLoading"
            @click="clearActiveLog"
          >
            Clear
          </button>
          <button
            type="button"
            class="m3-conn-btn st-pill-btn st-pill-btn--surface"
            :disabled="logLoading"
            @click="loadLogs"
          >
            {{ logLoading ? 'Refreshing...' : 'Refresh' }}
          </button>
        </div>
      </div>
      <M3Segmented
        v-model="logSource"
        :options="[
          { value: 'main', label: 'Identity Engine' },
          { value: 'guard', label: 'Startup & Stealth' },
        ]"
      />
      <div v-if="logLoading" class="hl-wave-progress">
        <M3WavyProgress variant="linear" :width="320" :thickness="3.5" label="Refreshing logs" />
      </div>
      <pre class="log-box t-mono-sm">{{ logContent }}</pre>
    </article>
  </M3Sheet>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import M3Sheet from '../m3/M3Sheet.vue'
import M3Switch from '../m3/M3Switch.vue'
import M3Segmented from '../m3/M3Segmented.vue'
import M3ShapeBadge from '../m3/M3ShapeBadge.vue'
import M3WavyProgress from '../m3/M3WavyProgress.vue'
import { useConfigStore } from '../../stores/config'
import { useSsaidStore } from '../../stores/ssaid'
import { evaluateDeviceSafety } from '../../utils/propSafety'
import { execCommand } from '../../utils/ksu'
import { showToast } from '../../utils/toast'

const props = defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [value: boolean] }>()

const configStore = useConfigStore()
const ssaidStore = useSsaidStore()

const logSource = ref<'main' | 'guard'>('main')
const logContent = ref('Loading logs...')
const logLoading = ref(false)
const repairingConfig = ref(false)

interface AuditRow {
  key: string
  scope: string
  field: string
  level: 'caution' | 'risky'
  message: string
}

const auditItems = computed<AuditRow[]>(() => {
  const rows: AuditRow[] = []

  if (configStore.isGlobalEnabled && configStore.globalConfig) {
    const base = configStore.globalConfig.template
      ? configStore.getTemplate(configStore.globalConfig.template)
      : null
    const rep = evaluateDeviceSafety({ ...(base || {}), ...configStore.globalConfig })
    for (const f of rep.findings) {
      rows.push({
        key: `global-${f.id}`,
        scope: 'Global Main Profile',
        field: f.field,
        level: f.level,
        message: f.message,
      })
    }
  }

  for (const app of configStore.getApps()) {
    const rep = evaluateDeviceSafety(app)
    for (const f of rep.findings) {
      rows.push({
        key: `app-${app.package}-${f.id}`,
        scope: app.package,
        field: f.field,
        level: f.level,
        message: f.message,
      })
    }
  }

  for (const [name, tpl] of Object.entries(configStore.getTemplates())) {
    const rep = evaluateDeviceSafety(tpl)
    for (const f of rep.findings) {
      rows.push({
        key: `tpl-${name}-${f.id}`,
        scope: `Profile: ${name}`,
        field: f.field,
        level: f.level,
        message: f.message,
      })
    }
  }

  return rows
})

function activeLogPath(): string {
  return logSource.value === 'main'
    ? '/data/adb/hollowx/logs/hollowx.log'
    : '/data/adb/hollowx/ssaid_bootguard.log'
}

async function loadLogs() {
  logLoading.value = true
  const path = activeLogPath()
  try {
    if (import.meta.env.DEV) {
      logContent.value =
        logSource.value === 'main'
          ? '[DEV PREVIEW] /data/adb/hollowx/logs/hollowx.log\n[HollowX] Zygisk hook ready (per-process COW + VFS + Binder)'
          : '[DEV PREVIEW] /data/adb/hollowx/ssaid_bootguard.log\n[boot-guard] Unified Boot-Guard ready (SSAID + Stealth + Zygisk)'
      return
    }
    const out = await execCommand(
      `tail -n 80 '${path}' 2>/dev/null || echo "No entries in ${path} yet."`
    )
    logContent.value = out.trim() || `No entries in ${path} yet.`
  } catch {
    logContent.value = `Unable to read ${path}`
  } finally {
    logLoading.value = false
  }
}

async function clearActiveLog() {
  const path = activeLogPath()
  try {
    if (!import.meta.env.DEV) {
      await execCommand(`: > '${path}' 2>/dev/null || true`)
    }
    logContent.value = `Cleared ${path}`
    showToast('Log cleared')
  } catch {
    showToast('Failed to clear log', 'error')
  }
}

watch(
  () => [props.modelValue, logSource.value] as const,
  ([open]) => {
    if (open) {
      void ssaidStore.refresh()
      void loadLogs()
    }
  }
)

async function onToggleBootGuard(next: boolean) {
  try {
    await ssaidStore.setBootGuard(next)
    showToast(next ? 'Auto-Recovery enabled' : 'Auto-Recovery disabled')
  } catch {
    showToast('Could not update Auto-Recovery', 'error')
  }
}

async function onResumeSafeMode() {
  try {
    await ssaidStore.clearSafeMode()
    showToast('Safe Mode cleared — restart your phone to resume', 'success')
  } catch {
    showToast('Could not clear Safe Mode', 'error')
  }
}

async function onRepairConfig() {
  repairingConfig.value = true
  try {
    await configStore.resetToDefaultConfig()
    showToast('Restored clean default configuration', 'success')
    await loadLogs()
  } catch {
    showToast('Could not write default configuration', 'error')
  } finally {
    repairingConfig.value = false
  }
}

async function onRetryLoadConfig() {
  await configStore.loadConfig()
  if (!configStore.configHealthError) {
    showToast('Configuration loaded cleanly', 'success')
  }
}
</script>

<style scoped>
.hl-card {
  border-radius: var(--md-shape-lg);
  background: var(--md-surface-container-low);
  border: 1px solid var(--md-outline-subtle);
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.hl-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.hl-log-actions {
  flex-shrink: 0;
}

.hl-title-wrap {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
  flex: 1;
}

.hl-wave-progress {
  display: flex;
  align-items: center;
}

.hl-wave-progress :deep(.m3-wavy-wrap) {
  width: 100%;
}

.hl-card--error {
  background: var(--md-error-container);
  border-color: transparent;
}

.hl-card--error .hl-title,
.hl-card--error .hl-sub {
  color: var(--md-on-error-container);
}

.hl-title {
  margin: 0;
  color: var(--md-on-surface);
}

.hl-sub {
  margin: 2px 0 0;
  color: var(--md-on-surface-variant);
}

.hl-banner {
  border-radius: var(--md-shape-md);
  padding: 12px 14px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.hl-banner--warn {
  background: var(--md-warning-container);
  color: var(--md-on-warning-container);
}

.hl-metrics {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.hl-metric {
  border-radius: 14px;
  background: var(--md-surface-container);
  padding: 11px 13px;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.hl-val {
  color: var(--md-primary);
}

.hl-badge {
  padding: 4px 11px;
  border-radius: var(--md-shape-full);
  flex-shrink: 0;
}

.hl-badge--ok {
  background: var(--md-success-container);
  color: var(--md-on-success-container);
}

.hl-badge--warn {
  background: var(--md-warning-container);
  color: var(--md-on-warning-container);
}

.audit-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.audit-row {
  border-radius: 14px;
  padding: 11px 13px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.audit-row--caution {
  background: var(--md-warning-container);
  color: var(--md-on-warning-container);
}

.audit-row--risky {
  background: var(--md-error-container);
  color: var(--md-on-error-container);
}

.audit-row-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.audit-msg {
  margin: 0;
  opacity: 0.92;
}

.log-box {
  margin: 0;
  padding: 14px;
  border-radius: 16px;
  background: var(--md-surface-container-lowest);
  border: 1px solid var(--md-outline-subtle);
  color: var(--md-on-surface-variant);
  overflow-x: auto;
  max-height: 240px;
  white-space: pre-wrap;
  word-break: break-word;
}
</style>
