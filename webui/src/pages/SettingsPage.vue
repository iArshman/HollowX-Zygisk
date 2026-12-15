<template>
  <div class="hx-page">
    <header class="hx-top-bar">
      <h1 class="hx-page-title">{{ t('settings.title') }}</h1>
    </header>

    <!-- Appearance -->
    <div class="hx-section-label">{{ t('settings.appearance') }}</div>
    <section class="hx-group">
      <div class="setting-stack">
        <span class="setting-head">{{ t('settings.theme') }}</span>
        <M3Segmented
          :model-value="settingsStore.theme"
          :options="themeOptions"
          @change="onThemeChange"
        />
      </div>

      <div class="setting-stack setting-divider">
        <span class="setting-head">{{ t('settings.accent') }}</span>
        <div class="seed-row" role="radiogroup" aria-label="Accent color">
          <button
            v-for="seed in ACCENT_SEEDS"
            :key="seed.id"
            type="button"
            class="seed-btn"
            :class="{ active: settingsStore.accentSeed === seed.id }"
            :aria-checked="settingsStore.accentSeed === seed.id"
            role="radio"
            @click="settingsStore.setAccentSeed(seed.id)"
          >
            <span class="seed-circle" :style="{ backgroundColor: seed.swatch }">
              <Check v-if="settingsStore.accentSeed === seed.id" :size="15" :stroke-width="3" />
            </span>
            <span class="seed-name">{{ seed.label }}</span>
          </button>
        </div>
      </div>

      <div class="hx-row setting-divider">
        <div class="hx-row-icon">
          <Languages :size="19" />
        </div>
        <div class="hx-row-body">
          <span class="hx-row-title">{{ t('settings.language') }}</span>
        </div>
        <select
          class="lang-select"
          :value="settingsStore.language"
          aria-label="Language"
          @change="onLanguageChange"
        >
          <option value="system">System</option>
          <option value="en">English</option>
          <option value="zh">简体中文</option>
          <option value="tr">Türkçe</option>
        </select>
      </div>
    </section>

    <!-- Protection & Safety -->
    <div class="hx-section-label">{{ t('settings.protection') }}</div>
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
          aria-label="Boot-Guard"
          @change="toggleBootGuard"
        />
      </div>

      <button type="button" class="hx-row hx-row--clickable" @click="auditOpen = true">
        <div
          class="hx-row-icon"
          :class="auditEntries.length > 0 ? 'hx-row-icon--warn' : 'hx-row-icon--success'"
        >
          <ShieldAlert v-if="auditEntries.length > 0" :size="20" />
          <ShieldCheck v-else :size="20" />
        </div>
        <div class="hx-row-body">
          <span class="hx-row-title">{{ t('settings.safety_audit') }}</span>
          <span class="hx-row-sub">
            {{
              auditEntries.length === 0
                ? t('settings.safety_clean')
                : t('settings.safety_issues', { count: totalFindings })
            }}
          </span>
        </div>
        <ChevronRight :size="18" class="hx-row-trail" />
      </button>

      <button type="button" class="hx-row hx-row--clickable" @click="restoreConfirmOpen = true">
        <div class="hx-row-icon hx-row-icon--error">
          <RotateCcw :size="19" />
        </div>
        <div class="hx-row-body">
          <span class="hx-row-title">{{ t('settings.restore_ssaid') }}</span>
          <span class="hx-row-sub">{{ t('settings.restore_ssaid_sub') }}</span>
        </div>
        <ChevronRight :size="18" class="hx-row-trail" />
      </button>
    </section>

    <!-- Tools -->
    <div class="hx-section-label">{{ t('settings.tools') }}</div>
    <section class="hx-group">
      <button type="button" class="hx-row hx-row--clickable" @click="triggerPropPicker">
        <div class="hx-row-icon hx-row-icon--primary">
          <FileUp :size="19" />
        </div>
        <div class="hx-row-body">
          <span class="hx-row-title">{{ t('settings.convert_prop') }}</span>
          <span class="hx-row-sub">{{ t('settings.convert_prop_sub') }}</span>
        </div>
        <ChevronRight :size="18" class="hx-row-trail" />
      </button>
      <input
        ref="fileInputRef"
        type="file"
        accept=".prop,.txt,.zip"
        class="hidden-file"
        @change="onPropFileSelected"
      />
    </section>

    <!-- Developer -->
    <div class="hx-section-label">{{ t('settings.developer') }}</div>
    <section class="hx-group">
      <div class="hx-row">
        <div class="hx-row-icon">
          <Lock :size="19" />
        </div>
        <div class="hx-row-body">
          <span class="hx-row-title">{{ t('settings.denylist') }}</span>
          <span class="hx-row-sub">{{ t('settings.denylist_sub') }}</span>
        </div>
        <M3Switch
          :model-value="Boolean(configStore.config.default_force_denylist_unmount)"
          aria-label="Default Force Denylist Unmount"
          @change="toggleDefaultDenylist"
        />
      </div>

      <div class="hx-row">
        <div class="hx-row-icon">
          <Bug :size="19" />
        </div>
        <div class="hx-row-body">
          <span class="hx-row-title">{{ t('settings.debug') }}</span>
          <span class="hx-row-sub">{{ t('settings.debug_sub') }}</span>
        </div>
        <M3Switch
          :model-value="Boolean(configStore.config.debug)"
          aria-label="Debug Logging"
          @change="toggleDebug"
        />
      </div>
    </section>

    <!-- About HollowX -->
    <div class="hx-section-label">{{ t('settings.about') }}</div>
    <section class="hx-group">
      <div class="hx-row">
        <div class="hx-row-icon hx-row-icon--primary">
          <Cpu :size="20" />
        </div>
        <div class="hx-row-body">
          <span class="hx-row-title">HollowX {{ configStore.moduleVersion || 'v2.0.0' }}</span>
          <span class="hx-row-sub">{{ t('settings.about_sub') }}</span>
        </div>
      </div>
    </section>

    <!-- Prop Safety Auditor Sheet -->
    <M3Sheet
      v-model="auditOpen"
      title="Prop Safety Auditor"
      subtitle="Detects Play Integrity & boot risks"
    >
      <div v-if="auditEntries.length === 0" class="audit-clean">
        <ShieldCheck :size="32" />
        <p>All Global, Per-App, and Saved profiles passed every safety check.</p>
      </div>
      <div v-else class="hx-group">
        <div v-for="entry in auditEntries" :key="entry.key" class="audit-item">
          <div class="audit-head">
            <span class="hx-row-title">{{ entry.label }}</span>
            <span class="audit-level" :class="`audit-level--${entry.level}`">
              {{ entry.level }}
            </span>
          </div>
          <ul class="audit-list">
            <li v-for="f in entry.findings" :key="f.id">
              <code class="mono">{{ f.field }}</code> — {{ f.message }}
            </li>
          </ul>
        </div>
      </div>
    </M3Sheet>

    <!-- Restore SSAID Confirmation Sheet -->
    <M3Sheet
      v-model="restoreConfirmOpen"
      title="Restore All Android IDs"
      subtitle="settings_ssaid.xml"
    >
      <p class="confirm-text">
        This will restore your original pre-HollowX Android IDs (SSAID) from the immutable backup
        and clear all per-app SSAID overrides. A reboot is required afterward.
      </p>
      <template #footer>
        <button type="button" class="hx-btn hx-btn--outlined" @click="restoreConfirmOpen = false">
          Cancel
        </button>
        <button type="button" class="hx-btn hx-btn--danger" @click="handleRestoreAllSsaid">
          Restore All
        </button>
      </template>
    </M3Sheet>

    <!-- Converted build.prop Result Sheet -->
    <M3Sheet
      v-model="convertSheetOpen"
      title="Save Extracted Profile"
      subtitle="Parsed from build.prop / ROM ZIP"
    >
      <label class="hx-field">
        <span class="hx-field-label">Profile Name</span>
        <input v-model="convertedName" class="hx-input mono" placeholder="e.g. extracted_device" />
      </label>
      <label class="hx-field">
        <span class="hx-field-label">Preview</span>
        <textarea v-model="convertedPreview" class="hx-textarea mono preview-area" readonly />
      </label>
      <template #footer>
        <button type="button" class="hx-btn hx-btn--outlined" @click="convertSheetOpen = false">
          Cancel
        </button>
        <button type="button" class="hx-btn hx-btn--filled" @click="saveConvertedProfile">
          Save Profile
        </button>
      </template>
    </M3Sheet>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  Bug,
  Check,
  ChevronRight,
  Cpu,
  FileUp,
  Languages,
  Lock,
  RotateCcw,
  ShieldAlert,
  ShieldCheck,
} from '@lucide/vue'
import { stringify as stringifyToml } from 'smol-toml'
import M3Segmented from '../components/m3/M3Segmented.vue'
import M3Switch from '../components/m3/M3Switch.vue'
import M3Sheet from '../components/m3/M3Sheet.vue'
import { useConfigStore } from '../stores/config'
import { useSettingsStore } from '../stores/settings'
import { useSsaidStore } from '../stores/ssaid'
import { ACCENT_SEEDS } from '../utils/theme'
import { evaluateDeviceSafety, type SafetyFinding } from '../utils/propSafety'
import {
  convertPropertyTextToTemplate,
  convertZipEntriesToTemplate,
} from '../utils/propsToTemplate'
import { readZipEntries } from '../utils/zipReader'
import { showToast } from '../utils/toast'
import { useI18n } from '../utils/i18n'
import type { Settings, Template } from '../types'

const { t } = useI18n()
const configStore = useConfigStore()
const settingsStore = useSettingsStore()
const ssaidStore = useSsaidStore()

const auditOpen = ref(false)
const restoreConfirmOpen = ref(false)
const fileInputRef = ref<{ click: () => void } | null>(null)
const convertSheetOpen = ref(false)
const convertedName = ref('')
const convertedTemplate = ref<Template | null>(null)
const convertedPreview = ref('')

const themeOptions = computed(() => [
  { value: 'system', label: t('settings.theme.system') },
  { value: 'light', label: t('settings.theme.light') },
  { value: 'dark', label: t('settings.theme.dark') },
])

interface AuditEntry {
  key: string
  label: string
  level: 'caution' | 'risky'
  findings: SafetyFinding[]
}

const auditEntries = computed<AuditEntry[]>(() => {
  const list: AuditEntry[] = []
  if (configStore.isGlobalEnabled) {
    const r = evaluateDeviceSafety(configStore.globalConfig)
    if (r.findings.length > 0 && r.level !== 'safe') {
      list.push({ key: 'global', label: 'Global Profile', level: r.level, findings: r.findings })
    }
  }
  for (const app of configStore.getApps()) {
    const r = evaluateDeviceSafety(app)
    if (r.findings.length > 0 && r.level !== 'safe') {
      list.push({
        key: `app:${app.package}`,
        label: app.package,
        level: r.level,
        findings: r.findings,
      })
    }
  }
  for (const [name, tpl] of Object.entries(configStore.getTemplates())) {
    const r = evaluateDeviceSafety(tpl)
    if (r.findings.length > 0 && r.level !== 'safe') {
      list.push({
        key: `tpl:${name}`,
        label: `Profile: ${name}`,
        level: r.level,
        findings: r.findings,
      })
    }
  }
  return list
})

const totalFindings = computed(() =>
  auditEntries.value.reduce((acc, item) => acc + item.findings.length, 0)
)

function onThemeChange(val: string) {
  settingsStore.setTheme(val as Settings['theme'])
}

function onLanguageChange(e: Event) {
  const val = (e.target as unknown as { value: string }).value as Settings['language']
  settingsStore.setLanguage(val)
}

async function toggleBootGuard(val: boolean) {
  await ssaidStore.setBootGuard(val)
  showToast(val ? 'Boot-Guard enabled' : 'Boot-Guard disabled')
}

async function toggleDebug(val: boolean) {
  await configStore.setDebug(val)
  showToast(val ? 'Debug logging enabled' : 'Debug logging disabled')
}

async function toggleDefaultDenylist(val: boolean) {
  await configStore.setDefaultForceDenylistUnmount(val)
  showToast('Updated default denylist unmount')
}

async function handleRestoreAllSsaid() {
  await ssaidStore.restoreAll()
  restoreConfirmOpen.value = false
  showToast('Original Android IDs restored. Reboot to apply.', 'success')
}

function triggerPropPicker() {
  fileInputRef.value?.click()
}

async function onPropFileSelected(e: Event) {
  const input = e.target as unknown as { files?: FileList | null; value: string }
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  try {
    let tpl: Template
    if (file.name.toLowerCase().endsWith('.zip')) {
      const entries = await readZipEntries(await file.arrayBuffer())
      tpl = convertZipEntriesToTemplate(entries).template
    } else {
      const text = await file.text()
      tpl = convertPropertyTextToTemplate(text).template
    }
    convertedTemplate.value = tpl
    convertedName.value = (tpl.device || tpl.model || 'extracted_profile')
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, '_')
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    convertedPreview.value = stringifyToml(tpl as any)
    convertSheetOpen.value = true
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to parse file', 'error')
  }
}

async function saveConvertedProfile() {
  if (!convertedTemplate.value || !convertedName.value.trim()) return
  await configStore.setTemplate(convertedName.value.trim(), convertedTemplate.value)
  convertSheetOpen.value = false
  showToast(`Saved "${convertedName.value.trim()}"`, 'success')
}
</script>

<style scoped>
.setting-stack {
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.setting-divider {
  border-top: 1px solid var(--md-outline-variant);
}

.setting-head {
  font-size: 14px;
  font-weight: 600;
  color: var(--md-on-surface);
}

.seed-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.seed-btn {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 6px 2px;
  border-radius: 12px;
}

.seed-circle {
  width: 36px;
  height: 36px;
  border-radius: 9999px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #ffffff;
  transition: transform 180ms var(--ease-emphasized);
}

.seed-btn.active .seed-circle {
  transform: scale(1.1);
  box-shadow:
    0 0 0 3px var(--md-surface-container-low),
    0 0 0 5px var(--md-primary);
}

.seed-name {
  font-size: 11px;
  font-weight: 600;
  color: var(--md-on-surface-variant);
}

.lang-select {
  padding: 8px 12px;
  border-radius: 10px;
  border: 1px solid var(--md-outline-variant);
  background: var(--md-surface-container);
  font-size: 13px;
  font-weight: 600;
}

.hidden-file {
  display: none;
}

.audit-clean {
  padding: 36px 16px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  text-align: center;
  color: var(--md-success);
}

.audit-clean p {
  margin: 0;
  font-size: 14px;
  color: var(--md-on-surface-variant);
}

.audit-item {
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.audit-item + .audit-item {
  border-top: 1px solid var(--md-outline-variant);
}

.audit-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.audit-level {
  font-size: 12px;
  font-weight: 700;
  text-transform: capitalize;
}

.audit-level--caution {
  color: var(--md-warning);
}

.audit-level--risky {
  color: var(--md-error);
}

.audit-list {
  margin: 0;
  padding-left: 18px;
  font-size: 13px;
  color: var(--md-on-surface-variant);
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.confirm-text {
  margin: 0;
  font-size: 14px;
  line-height: 1.55;
  color: var(--md-on-surface-variant);
}

.preview-area {
  min-height: 180px;
}
</style>
