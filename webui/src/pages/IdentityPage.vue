<template>
  <TopAppBar title="Profiles" subtitle="Saved phones for your device or apps" />

  <main class="st-main m3-stagger">
    <!-- Expressive Connected Action Group -->
    <div class="m3-connected-group action-bar">
      <button
        type="button"
        class="m3-conn-btn st-pill-btn st-pill-btn--primary st-pill-btn--lg add-btn"
        @click="openAddPicker('curated')"
      >
        <span class="material-symbols-outlined" style="font-size: 20px" aria-hidden="true">
          add
        </span>
        <span>Add Phone</span>
      </button>
      <button
        type="button"
        class="m3-conn-btn st-pill-btn st-pill-btn--tonal st-pill-btn--lg"
        @click="openAddPicker('catalog')"
      >
        <span class="material-symbols-outlined" style="font-size: 19px" aria-hidden="true">
          search
        </span>
        <span>54k+</span>
      </button>
      <button
        type="button"
        class="m3-conn-btn st-pill-btn st-pill-btn--surface st-pill-btn--lg import-btn"
        aria-label="Import phone profile"
        @click="triggerImport"
      >
        <span class="material-symbols-outlined" style="font-size: 21px" aria-hidden="true">
          upload_file
        </span>
      </button>
      <input
        ref="importInput"
        type="file"
        accept=".persona,.json,.prop,.txt,.zip"
        class="sr-hidden"
        @change="onImportFile"
      />
    </div>

    <!-- Empty State -->
    <div v-if="personaEntries.length === 0" class="id-empty">
      <M3ShapeBadge
        shape="softBurst"
        :size="64"
        bg="var(--md-primary-container)"
        fg="var(--md-on-primary-container)"
        animated
      >
        <span
          class="material-symbols-outlined is-filled"
          style="font-size: 28px"
          aria-hidden="true"
        >
          devices
        </span>
      </M3ShapeBadge>
      <h2 class="t-title-md empty-title">No Phone Profiles Yet</h2>
      <p class="t-body-sm">
        Pick any popular flagship or certified phone to use as your Main Profile or assign to
        specific apps.
      </p>
      <button
        type="button"
        class="st-pill-btn st-pill-btn--tonal"
        @click="openAddPicker('curated')"
      >
        Browse Popular Phones
      </button>
    </div>

    <!-- Unified Device Profile Cards -->
    <div v-else class="persona-list">
      <article
        v-for="[name, tpl] in personaEntries"
        :key="name"
        class="persona-card"
        :class="{ 'is-active': isActiveGlobalPersona(name) }"
      >
        <header class="persona-head">
          <div class="persona-left">
            <M3ShapeBadge
              :shape="isActiveGlobalPersona(name) ? 'cookie9' : 'pentagon'"
              :size="48"
              :bg="
                isActiveGlobalPersona(name)
                  ? 'var(--md-primary-container)'
                  : 'var(--md-surface-container-high)'
              "
              :fg="
                isActiveGlobalPersona(name)
                  ? 'var(--md-on-primary-container)'
                  : 'var(--md-on-surface-variant)'
              "
              animated
            >
              <span
                class="material-symbols-outlined"
                :class="{ 'is-filled': isActiveGlobalPersona(name) }"
                style="font-size: 22px"
                aria-hidden="true"
              >
                smartphone
              </span>
            </M3ShapeBadge>
            <div class="persona-info">
              <div class="persona-title-row">
                <h2 class="t-title-md persona-name truncate">
                  {{ tpl.marketname || name }}
                </h2>
                <span v-if="isActiveGlobalPersona(name)" class="status-badge status-badge--main">
                  Main Active
                </span>
                <span v-if="templateAppCount(tpl) > 0" class="status-badge status-badge--apps">
                  {{ templateAppCount(tpl) }} {{ templateAppCount(tpl) === 1 ? 'App' : 'Apps' }}
                </span>
              </div>
              <p class="t-mono-sm persona-spec truncate">{{ formatPrimaryLine(tpl, name) }}</p>
            </div>
          </div>

          <div class="persona-head-actions">
            <button
              type="button"
              class="icon-action-btn"
              aria-label="Edit device profile"
              @click="openEditor(name, tpl)"
            >
              <span class="material-symbols-outlined" style="font-size: 19px" aria-hidden="true">
                edit
              </span>
            </button>
            <button
              type="button"
              class="icon-action-btn"
              aria-label="Export device profile"
              @click="exportPersona(name, tpl)"
            >
              <span class="material-symbols-outlined" style="font-size: 19px" aria-hidden="true">
                ios_share
              </span>
            </button>
          </div>
        </header>

        <!-- Hardware Spec Chips -->
        <div class="spec-chips">
          <span v-if="tpl.android_version" class="spec-chip t-label-md">
            Android {{ tpl.android_version }}
          </span>
          <span v-if="tpl.soc_model" class="spec-chip t-label-md">
            {{ tpl.soc_model }}
          </span>
          <span v-else-if="tpl.soc_platform" class="spec-chip t-label-md">
            {{ tpl.soc_platform }}
          </span>
          <span v-if="tpl.ram_gb || tpl.storage_gb" class="spec-chip t-label-md">
            {{
              [tpl.ram_gb ? `${tpl.ram_gb}GB RAM` : '', tpl.storage_gb ? `${tpl.storage_gb}GB` : '']
                .filter(Boolean)
                .join(' • ')
            }}
          </span>
          <span v-if="tpl.drm_security_level" class="spec-chip spec-chip--drm t-label-md">
            {{ tpl.drm_security_level === 'L1' ? 'Streaming HD' : 'Streaming SD' }}
          </span>
          <span v-if="personaSsaidCount(tpl) > 0" class="spec-chip spec-chip--drm t-label-md">
            {{ personaSsaidCount(tpl) }} Private ID{{ personaSsaidCount(tpl) === 1 ? '' : 's' }}
          </span>
        </div>

        <p v-if="templateAppCount(tpl) > 0" class="t-body-sm assigned-line truncate">
          Assigned: {{ formatAssignedApps(tpl) }}
        </p>

        <!-- Dual Connected Global + Per-App Actions -->
        <footer class="m3-connected-group persona-footer">
          <button
            v-if="isActiveGlobalPersona(name)"
            type="button"
            class="m3-conn-btn st-pill-btn st-pill-btn--error footer-btn"
            @click="deactivateGlobal"
          >
            Pause Main
          </button>
          <button
            v-else
            type="button"
            class="m3-conn-btn st-pill-btn st-pill-btn--secondary footer-btn"
            @click="activateGlobal(name)"
          >
            Set as Main
          </button>

          <button
            type="button"
            class="m3-conn-btn st-pill-btn st-pill-btn--primary footer-btn"
            @click="openAssignSheet(name, tpl)"
          >
            <span class="material-symbols-outlined" style="font-size: 17px" aria-hidden="true">
              apps
            </span>
            <span>Assign Apps</span>
          </button>
        </footer>
      </article>
    </div>

    <DevicePickerSheet
      v-model="pickerOpen"
      :initial-tab="pickerInitialTab"
      title="Add Phone Profile"
      @select="onDevicePicked"
    />

    <ProfileEditorSheet
      v-model="editorOpen"
      :template-name="editingName"
      :template-data="editingTemplate"
    />

    <!-- Assign Profile to Apps Multi-Select Sheet -->
    <M3Sheet
      v-model="assignSheetOpen"
      :title="`Assign ${assignTargetDisplay}`"
      subtitle="Choose which apps should see this phone"
      full-height
    >
      <div class="st-search-pill">
        <span
          class="material-symbols-outlined search-ico"
          style="font-size: 20px"
          aria-hidden="true"
        >
          search
        </span>
        <input
          v-model="assignSearch"
          type="search"
          placeholder="Search installed apps..."
          autocomplete="off"
        />
      </div>

      <div class="m3-group">
        <button
          v-for="app in filteredAssignApps"
          :key="app.packageName"
          type="button"
          class="m3-group-item assign-row"
          :class="{ 'is-selected': selectedPackages.has(app.packageName) }"
          @click="toggleAssignPkg(app.packageName)"
        >
          <div class="assign-copy">
            <div class="t-title-sm assign-name truncate">{{ app.appName }}</div>
            <div class="t-mono-sm assign-pkg truncate">{{ app.packageName }}</div>
          </div>
          <span
            class="material-symbols-outlined assign-check"
            :class="{
              'is-checked': selectedPackages.has(app.packageName),
              'is-filled': selectedPackages.has(app.packageName),
            }"
            style="font-size: 22px"
            aria-hidden="true"
          >
            {{ selectedPackages.has(app.packageName) ? 'check_circle' : 'radio_button_unchecked' }}
          </span>
        </button>
      </div>

      <template #footer>
        <button
          type="button"
          class="st-pill-btn st-pill-btn--surface st-pill-btn--lg"
          @click="assignSheetOpen = false"
        >
          Cancel
        </button>
        <button
          type="button"
          class="st-pill-btn st-pill-btn--primary st-pill-btn--lg assign-save"
          :disabled="savingAssign"
          @click="saveAssignApps"
        >
          {{ savingAssign ? 'Applying...' : `Apply to ${selectedPackages.size} App(s)` }}
        </button>
      </template>
    </M3Sheet>
  </main>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import TopAppBar from '../components/m3/TopAppBar.vue'
import M3Sheet from '../components/m3/M3Sheet.vue'
import M3ShapeBadge from '../components/m3/M3ShapeBadge.vue'
import DevicePickerSheet, { type DevicePickResult } from '../components/m3/DevicePickerSheet.vue'
import ProfileEditorSheet from '../components/sheets/ProfileEditorSheet.vue'
import { useConfigStore } from '../stores/config'
import { useAppsStore } from '../stores/apps'
import { useSsaidStore } from '../stores/ssaid'
import { isValidSsaid } from '../utils/offlinePresets'
import type { Template } from '../types'
import {
  convertPropertyTextToTemplate,
  convertZipEntriesToTemplate,
} from '../utils/propsToTemplate'
import { parsePersonaText } from '../utils/personaParser'
import { saveExportFile } from '../utils/ksu'
import { readZipEntries } from '../utils/zipReader'
import { showToast } from '../utils/toast'

const configStore = useConfigStore()
const appsStore = useAppsStore()
const ssaidStore = useSsaidStore()

const pickerOpen = ref(false)
const pickerInitialTab = ref<'saved' | 'curated' | 'catalog'>('curated')
const editorOpen = ref(false)
const editingName = ref('')
const editingTemplate = ref<Template | null>(null)
const importInput = ref<{ click: () => void; value: string } | null>(null)

const assignSheetOpen = ref(false)
const assignTemplateName = ref('')
const assignSearch = ref('')
const selectedPackages = ref<Set<string>>(new Set())
const savingAssign = ref(false)

const personaEntries = computed<[string, Template][]>(() => {
  return Object.entries(configStore.getTemplates())
})

const assignTargetDisplay = computed(() => {
  const tpl = assignTemplateName.value
    ? configStore.getTemplate(assignTemplateName.value)
    : undefined
  return tpl?.marketname || assignTemplateName.value || 'Profile'
})

const filteredAssignApps = computed(() => {
  const q = assignSearch.value.trim().toLowerCase()
  const list = appsStore.installedApps
  const sorted = [...list].sort((a, b) => {
    const aSel = selectedPackages.value.has(a.packageName) ? 0 : 1
    const bSel = selectedPackages.value.has(b.packageName) ? 0 : 1
    if (aSel !== bSel) return aSel - bSel
    return a.appName.localeCompare(b.appName)
  })
  if (!q) return sorted
  return sorted.filter(
    (a) => a.appName.toLowerCase().includes(q) || a.packageName.toLowerCase().includes(q)
  )
})

function isActiveGlobalPersona(name: string): boolean {
  if (!configStore.isGlobalEnabled) return false
  const g = configStore.globalConfig
  if (g?.template) return g.template === name
  const tpl = configStore.getTemplate(name)
  return Boolean(
    tpl?.model && g?.model === tpl.model && tpl?.fingerprint && g?.fingerprint === tpl.fingerprint
  )
}

function templateAppCount(tpl: Template): number {
  return tpl.packages?.length || 0
}

function personaSsaidCount(tpl: Template): number {
  const pkgSet = new Set(tpl.packages || [])
  const fromStore = ssaidStore.targets.filter((t) => pkgSet.has(t.package)).length
  const fromSaved = Object.keys(tpl.ssaid_targets || {}).length
  return Math.max(fromStore, fromSaved)
}

async function applyPersonaSsaids(tpl?: Template | null) {
  if (!tpl?.ssaid_targets) return
  for (const [pkg, hex] of Object.entries(tpl.ssaid_targets)) {
    if (pkg && isValidSsaid(hex)) {
      try {
        await ssaidStore.setTarget(pkg, hex)
      } catch {
        // ignore invalid/unapplied SSAID targets
      }
    }
  }
}

function formatPrimaryLine(tpl: Template, fallbackName: string): string {
  const parts = [tpl.brand || tpl.manufacturer, tpl.model, tpl.device].filter(Boolean)
  return parts.length > 0 ? parts.join(' • ') : fallbackName
}

function formatAssignedApps(tpl: Template): string {
  const pkgs = tpl.packages || []
  const names = pkgs.slice(0, 3).map((pkg) => {
    const found = appsStore.installedApps.find((a) => a.packageName === pkg)
    return found?.appName || pkg.split('.').pop() || pkg
  })
  return pkgs.length > 3 ? `${names.join(', ')} +${pkgs.length - 3}` : names.join(', ')
}

function openAddPicker(tab: 'curated' | 'catalog') {
  pickerInitialTab.value = tab
  pickerOpen.value = true
}

async function onDevicePicked(result: DevicePickResult) {
  if (result.source === 'saved') {
    openEditor(result.name, result.template)
    return
  }
  try {
    let key = result.name.trim() || 'New Profile'
    const existing = configStore.getTemplates()
    if (existing[key]) {
      let i = 2
      while (existing[`${key} (${i})`]) i += 1
      key = `${key} (${i})`
    }
    await configStore.setTemplate(key, result.template)
    showToast(`Added "${key}"`, 'success')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to save device profile', 'error')
  }
}

function openEditor(name: string, tpl: Template) {
  editingName.value = name
  editingTemplate.value = { ...tpl }
  editorOpen.value = true
}

async function activateGlobal(name: string) {
  try {
    const tpl = configStore.getTemplate(name)
    await configStore.setGlobalFromTemplate(name)
    await applyPersonaSsaids(tpl)
    showToast(`Main Profile set to ${tpl?.marketname || name}`, 'success')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to set Main Profile', 'error')
  }
}

async function deactivateGlobal() {
  try {
    await configStore.setGlobalEnabled(false)
    showToast('Main Profile paused (per-app overrides stay active)')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to pause Main Profile', 'error')
  }
}

async function openAssignSheet(name: string, tpl: Template) {
  assignTemplateName.value = name
  assignSearch.value = ''
  selectedPackages.value = new Set(tpl.packages || [])
  assignSheetOpen.value = true
  if (appsStore.installedApps.length === 0) {
    await appsStore.ensureUserAppsLoaded()
  }
}

function toggleAssignPkg(pkg: string) {
  const next = new Set(selectedPackages.value)
  if (next.has(pkg)) next.delete(pkg)
  else next.add(pkg)
  selectedPackages.value = next
}

async function saveAssignApps() {
  if (!assignTemplateName.value) return
  savingAssign.value = true
  try {
    await configStore.setTemplatePackages(
      assignTemplateName.value,
      Array.from(selectedPackages.value)
    )
    showToast(`Assigned to ${selectedPackages.value.size} app(s)`, 'success')
    assignSheetOpen.value = false
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to assign apps', 'error')
  } finally {
    savingAssign.value = false
  }
}

async function exportPersona(name: string, tpl: Template) {
  try {
    const ssaidMap: Record<string, string> = { ...(tpl.ssaid_targets || {}) }
    const pkgSet = new Set(tpl.packages || [])
    for (const entry of ssaidStore.targets) {
      if (pkgSet.has(entry.package)) {
        ssaidMap[entry.package] = entry.ssaid
      }
    }
    const payloadObj =
      Object.keys(ssaidMap).length > 0
        ? { name, ...tpl, ssaid_targets: ssaidMap }
        : { name, ...tpl }
    const payload = JSON.stringify(payloadObj, null, 2)
    const filename = `${name.replace(/[^a-zA-Z0-9_-]+/g, '_')}.persona`
    const saved = await saveExportFile(filename, payload, 'application/json')
    showToast(`Exported to ${saved}`, 'success')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Export failed', 'error')
  }
}

function triggerImport() {
  importInput.value?.click()
}

async function onImportFile(e: Event) {
  const target = e.target as unknown as { files?: FileList; value: string }
  const file = target.files?.[0]
  if (!file) return
  try {
    const lower = file.name.toLowerCase()
    let importedName = file.name.replace(/\.(persona|json|prop|txt|zip)$/i, '') || 'Imported Device'
    let importedTpl: Template

    if (lower.endsWith('.zip')) {
      const buf = await file.arrayBuffer()
      const entries = await readZipEntries(buf)
      const res = convertZipEntriesToTemplate(entries)
      importedTpl = res.template
      if (res.name) importedName = res.name
    } else if (lower.endsWith('.persona') || lower.endsWith('.json')) {
      const res = parsePersonaText(await file.text(), importedName)
      importedTpl = res.template
      if (res.name) importedName = res.name
    } else {
      const res = convertPropertyTextToTemplate(await file.text())
      importedTpl = res.template
      if (res.name) importedName = res.name
    }

    await configStore.setTemplate(importedName, importedTpl)
    await applyPersonaSsaids(importedTpl)
    showToast(`Imported "${importedName}"`, 'success')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Could not import file', 'error')
  } finally {
    target.value = ''
  }
}
</script>

<style scoped>
.action-bar {
  display: flex;
  align-items: stretch;
}

.add-btn {
  flex: 1;
}

.import-btn {
  min-width: 52px;
  padding: 0 14px;
}

.sr-hidden {
  display: none;
}

.persona-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.persona-card {
  border-radius: var(--md-shape-lg);
  background: var(--md-surface-container-low);
  border: 1.5px solid var(--md-outline-subtle);
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  transition:
    background var(--dur-state) var(--ease-state),
    border-color var(--dur-state) var(--ease-state),
    transform var(--dur-spring) var(--ease-spring);
}

.persona-card:hover {
  transform: translateY(-1px);
  background: var(--md-surface-container);
}

.persona-card.is-active {
  background: var(--md-primary-container-soft);
  border-color: var(--md-primary);
}

.persona-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 8px;
}

.persona-left {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
  flex: 1;
}

.persona-info {
  min-width: 0;
  flex: 1;
}

.persona-title-row {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
}

.persona-name {
  margin: 0;
  color: var(--md-on-surface);
}

.status-badge {
  padding: 2px 9px;
  border-radius: var(--md-shape-full);
  font-size: 11px;
  font-weight: 700;
  line-height: 16px;
  flex-shrink: 0;
}

.status-badge--main {
  background: var(--md-success-container);
  color: var(--md-on-success-container);
}

.status-badge--apps {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
}

.persona-spec {
  margin: 2px 0 0;
  color: var(--md-on-surface-variant);
}

.persona-head-actions {
  display: flex;
  align-items: center;
  gap: 2px;
  flex-shrink: 0;
}

.icon-action-btn {
  width: 42px;
  height: 42px;
  border-radius: var(--md-shape-full);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--md-on-surface-variant);
  transition: background var(--dur-state) var(--ease-state);
}

.icon-action-btn:hover {
  background: var(--md-surface-container-high);
  color: var(--md-on-surface);
}

.icon-action-btn:active {
  background: var(--md-surface-container-highest);
}

.spec-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.spec-chip {
  padding: 4px 11px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container);
  color: var(--md-on-surface-variant);
}

.spec-chip--drm {
  background: var(--md-tertiary-container);
  color: var(--md-on-tertiary-container);
}

.assigned-line {
  margin: 0;
  color: var(--md-on-surface-variant);
}

.persona-footer {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  padding-top: 10px;
  border-top: 1px solid var(--md-outline-subtle);
}

.footer-btn {
  width: 100%;
  min-height: 44px;
  justify-content: center;
}

.id-empty {
  padding: 44px 20px;
  border-radius: var(--md-shape-lg);
  background: var(--md-surface-container-low);
  border: 1px solid var(--md-outline-subtle);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  text-align: center;
  color: var(--md-on-surface-variant);
}

.empty-title {
  margin: 2px 0 0;
  color: var(--md-on-surface);
}

.id-empty p {
  margin: 0;
  max-width: 280px;
}

.search-ico {
  color: var(--md-on-surface-variant);
  flex-shrink: 0;
}

.assign-row {
  width: 100%;
  padding: 13px 16px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  text-align: left;
}

.assign-row.is-selected {
  background: var(--md-primary-container-soft);
}

.assign-copy {
  min-width: 0;
  flex: 1;
}

.assign-name {
  color: var(--md-on-surface);
}

.assign-pkg {
  color: var(--md-on-surface-variant);
}

.assign-check {
  color: var(--md-on-surface-variant);
  flex-shrink: 0;
  transition: transform var(--dur-spring-fast) var(--ease-spring-fast);
}

.assign-check.is-checked {
  color: var(--md-primary);
  animation: m3-pop-in var(--dur-spring-fast) var(--ease-spring-fast) both;
}

.assign-save {
  flex: 1;
}
</style>
