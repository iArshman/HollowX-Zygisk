<template>
  <M3Sheet
    :model-value="modelValue"
    title="Health & Logs"
    subtitle="Boot-Guard, Prop Safety Auditor & Zygisk diagnostics"
    full-height
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <!-- 1. Boot-Guard & Safe Mode Status -->
    <article class="hl-card">
      <div class="hl-head">
        <div class="hl-title-wrap">
          <span
            class="material-symbols-outlined hl-ico"
            :class="ssaidStore.safeMode ? 'hl-ico--warn' : 'hl-ico--ok'"
            style="font-size: 22px"
          >
            {{ ssaidStore.safeMode ? 'gpp_maybe' : 'verified_user' }}
          </span>
          <div>
            <h3 class="t-title-md hl-title">Boot-Guard Auto-Recovery</h3>
            <p class="t-body-sm hl-sub">
              {{
                ssaidStore.safeMode
                  ? 'Safe Mode active — spoofing paused after repeated boot failures'
                  : ssaidStore.bootGuardEnabled
                    ? 'Active — auto-pauses module after 2 failed boots'
                    : 'Disabled — enable to protect against bootloops'
              }}
            </p>
          </div>
        </div>
        <M3Switch
          size="md"
          :model-value="ssaidStore.bootGuardEnabled"
          @update:model-value="onToggleBootGuard"
        />
      </div>

      <div v-if="ssaidStore.safeMode" class="hl-banner hl-banner--warn">
        <span class="t-body-sm">
          HollowX paused spoofing after {{ ssaidStore.bootAttempts }} incomplete boot(s).
        </span>
        <button type="button" class="st-pill-btn st-pill-btn--primary" @click="onResumeSafeMode">
          Resume
        </button>
      </div>

      <div class="hl-metrics">
        <div class="hl-metric">
          <span class="t-body-sm hl-sub">SSAID Engine</span>
          <span class="t-mono-md hl-val">
            {{ ssaidStore.abxSupported ? 'ABX + XML Ready' : 'Legacy XML' }}
          </span>
        </div>
        <div class="hl-metric">
          <span class="t-body-sm hl-sub">Active App IDs</span>
          <span class="t-mono-md hl-val tabular">
            {{ ssaidStore.targetCount }} configured • {{ ssaidStore.appliedCount }} applied
          </span>
        </div>
      </div>
    </article>

    <!-- 2. Prop Safety Auditor -->
    <article class="hl-card">
      <div class="hl-head">
        <h3 class="t-title-md hl-title">Prop Safety Auditor</h3>
        <span
          class="hl-badge t-label-md"
          :class="auditItems.length === 0 ? 'hl-badge--ok' : 'hl-badge--warn'"
        >
          {{ auditItems.length === 0 ? 'All Safe' : `${auditItems.length} Notice(s)` }}
        </span>
      </div>

      <p v-if="auditItems.length === 0" class="t-body-sm hl-sub">
        All Global, Per-App, and saved Persona properties passed safety checks (no risky
        bootloader/keystore overrides or Android/SDK mismatches).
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

    <!-- 3. Recent HollowX Zygisk Log -->
    <article class="hl-card">
      <div class="hl-head">
        <h3 class="t-title-md hl-title">Module Log</h3>
        <button
          type="button"
          class="st-pill-btn st-pill-btn--surface"
          :disabled="logLoading"
          @click="loadLogs"
        >
          {{ logLoading ? 'Refreshing...' : 'Refresh' }}
        </button>
      </div>
      <pre class="log-box t-mono-sm">{{ logContent }}</pre>
    </article>
  </M3Sheet>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import M3Sheet from '../m3/M3Sheet.vue'
import M3Switch from '../m3/M3Switch.vue'
import { useConfigStore } from '../../stores/config'
import { useSsaidStore } from '../../stores/ssaid'
import { evaluateDeviceSafety } from '../../utils/propSafety'
import { execCommand } from '../../utils/ksu'
import { showToast } from '../../utils/toast'

const props = defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [value: boolean] }>()

const configStore = useConfigStore()
const ssaidStore = useSsaidStore()

const logContent = ref('Loading /data/adb/hollowx/logs/hollowx.log ...')
const logLoading = ref(false)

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
        scope: `Persona: ${name}`,
        field: f.field,
        level: f.level,
        message: f.message,
      })
    }
  }
  return rows
})

async function loadLogs() {
  logLoading.value = true
  try {
    if (import.meta.env?.DEV) {
      logContent.value =
        '[HollowX] Zygisk hook initialized (per-process COW)\n' +
        '[HollowX] Config loaded: /data/adb/hollowx/config/config.toml\n' +
        '[HollowX] Boot-Guard armed: boot_attempts=0, safe_mode=0\n' +
        '[HollowX] All active hooks healthy.'
      return
    }
    const out = await execCommand(
      'tail -n 60 /data/adb/hollowx/logs/hollowx.log 2>/dev/null || echo "No log file yet. Enable Debug Logging in Settings for verbose hook logs."'
    )
    logContent.value = out.trim() || 'No log entries yet.'
  } catch {
    logContent.value = 'Unable to read /data/adb/hollowx/logs/hollowx.log'
  } finally {
    logLoading.value = false
  }
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      void ssaidStore.refresh()
      void loadLogs()
    }
  }
)

async function onToggleBootGuard(next: boolean) {
  try {
    await ssaidStore.setBootGuard(next)
    showToast(next ? 'Boot-Guard enabled' : 'Boot-Guard disabled')
  } catch {
    showToast('Failed to update Boot-Guard', 'error')
  }
}

async function onResumeSafeMode() {
  try {
    await ssaidStore.clearSafeMode()
    showToast('Safe Mode cleared — reboot to re-enable hooks', 'success')
  } catch {
    showToast('Failed to clear Safe Mode', 'error')
  }
}
</script>

<style scoped>
.hl-card {
  border-radius: 16px;
  background: var(--md-surface-container-low);
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.hl-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.hl-title-wrap {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  min-width: 0;
  flex: 1;
}

.hl-ico {
  flex-shrink: 0;
  margin-top: 2px;
}

.hl-ico--ok {
  color: var(--md-success);
}

.hl-ico--warn {
  color: var(--md-warning);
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
  border-radius: 12px;
  padding: 10px 12px;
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
  border-radius: 12px;
  background: var(--md-surface-container);
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.hl-val {
  color: var(--md-primary);
}

.hl-badge {
  padding: 3px 10px;
  border-radius: 9999px;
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
  border-radius: 12px;
  padding: 10px 12px;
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
  padding: 12px;
  border-radius: 12px;
  background: var(--md-surface-container-lowest);
  color: var(--md-on-surface-variant);
  overflow-x: auto;
  max-height: 220px;
  white-space: pre-wrap;
  word-break: break-word;
}
</style>
