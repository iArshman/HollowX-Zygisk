<template>
  <TopAppBar title="Personas" subtitle="Global profiles & app templates" />

  <main class="st-main">
    <!-- Material 3 Expressive Segmented Pill Switch -->
    <M3Segmented
      v-model="activeTab"
      :options="[
        { value: 'personas', label: 'Global Personas', icon: 'badge' },
        { value: 'templates', label: 'App Templates', icon: 'library_books' },
      ]"
    />

    <!-- GLOBAL PERSONAS PANEL -->
    <section v-if="activeTab === 'personas'" class="id-panel">
      <p class="t-body-sm panel-hint">
        Global Personas set your device identity system-wide. Individual apps can still use a
        different template in Apps.
      </p>

      <!-- Action Toolbar -->
      <div class="action-bar">
        <button
          type="button"
          class="st-pill-btn st-pill-btn--primary gen-btn"
          @click="openCatalogForPersona('curated')"
        >
          <span class="material-symbols-outlined" style="font-size: 18px" aria-hidden="true">
            add
          </span>
          <span>Generate Persona</span>
        </button>

        <button type="button" class="import-chip t-label-md" @click="triggerImport">
          <span
            class="material-symbols-outlined import-ico"
            style="font-size: 16px"
            aria-hidden="true"
          >
            download
          </span>
          <span>Import .persona</span>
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
        <span class="material-symbols-outlined" style="font-size: 28px" aria-hidden="true">
          devices
        </span>
        <p class="t-body-md">
          No personas saved yet. Generate one from 16 flagships or 54,827 Play-certified models.
        </p>
      </div>

      <!-- Persona Cards -->
      <article
        v-for="[name, tpl] in personaEntries"
        :key="name"
        class="persona-card"
        :class="{ 'is-active': isActiveGlobalPersona(name) }"
      >
        <header class="persona-head">
          <div class="persona-info">
            <div class="persona-title-row">
              <h2 class="t-title-lg persona-name truncate">{{ name }}</h2>
              <span v-if="isActiveGlobalPersona(name)" class="active-badge t-label-md">Active</span>
            </div>
            <p class="t-mono-md persona-spec truncate">{{ formatSpec(tpl) }}</p>
          </div>
          <button
            type="button"
            class="export-icon-btn"
            aria-label="Export persona"
            @click="exportPersona(name, tpl)"
          >
            <span class="material-symbols-outlined" style="font-size: 20px" aria-hidden="true">
              ios_share
            </span>
          </button>
        </header>

        <footer class="persona-footer">
          <button
            type="button"
            class="st-pill-btn st-pill-btn--surface"
            @click="openEditor(name, tpl)"
          >
            Edit Props
          </button>
          <button
            v-if="isActiveGlobalPersona(name)"
            type="button"
            class="st-pill-btn st-pill-btn--error"
            @click="deactivateGlobal"
          >
            Deactivate
          </button>
          <button
            v-else
            type="button"
            class="st-pill-btn st-pill-btn--primary"
            @click="activateGlobal(name)"
          >
            Activate
          </button>
        </footer>
      </article>
    </section>

    <!-- APP TEMPLATES PANEL -->
    <section v-else class="id-panel">
      <div class="tpl-bar">
        <span class="t-title-sm tpl-heading">Saved &amp; 54k Catalog</span>
        <button
          type="button"
          class="st-pill-btn st-pill-btn--secondary"
          @click="openCatalogForPersona('catalog')"
        >
          <span class="material-symbols-outlined" style="font-size: 16px" aria-hidden="true">
            travel_explore
          </span>
          <span>54k Device Catalog</span>
        </button>
      </div>

      <div v-if="personaEntries.length === 0" class="id-empty">
        <span class="material-symbols-outlined" style="font-size: 28px" aria-hidden="true">
          library_books
        </span>
        <p class="t-body-md">
          Browse the 54,827 device catalog to save templates for per-app spoofing.
        </p>
      </div>

      <article
        v-for="[name, tpl] in personaEntries"
        :key="`tpl-${name}`"
        class="tpl-card"
        @click="openEditor(name, tpl)"
      >
        <div class="tpl-top">
          <h3 class="t-title-md tpl-name truncate">{{ name }}</h3>
          <span class="apps-count-pill t-label-md">
            {{ templateAppCount(tpl) }} {{ templateAppCount(tpl) === 1 ? 'App' : 'Apps' }}
          </span>
        </div>
        <p class="t-mono-md tpl-spec truncate">{{ formatTemplateLine(tpl) }}</p>
      </article>
    </section>

    <DevicePickerSheet
      v-model="pickerOpen"
      :initial-tab="pickerInitialTab"
      title="Generate Persona / Template"
      @select="onDevicePicked"
    />

    <ProfileEditorSheet
      v-model="editorOpen"
      :template-name="editingName"
      :template-data="editingTemplate"
    />
  </main>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import TopAppBar from '../components/m3/TopAppBar.vue'
import M3Segmented from '../components/m3/M3Segmented.vue'
import DevicePickerSheet, { type DevicePickResult } from '../components/m3/DevicePickerSheet.vue'
import ProfileEditorSheet from '../components/sheets/ProfileEditorSheet.vue'
import { useConfigStore } from '../stores/config'
import type { Template } from '../types'
import {
  convertPropertyTextToTemplate,
  convertZipEntriesToTemplate,
} from '../utils/propsToTemplate'
import { readZipEntries } from '../utils/zipReader'
import { showToast } from '../utils/toast'

const configStore = useConfigStore()

const activeTab = ref<'personas' | 'templates'>('personas')
const pickerOpen = ref(false)
const pickerInitialTab = ref<'saved' | 'curated' | 'catalog'>('curated')

const editorOpen = ref(false)
const editingName = ref('')
const editingTemplate = ref<Template | null>(null)

const importInput = ref<{ click: () => void; value: string } | null>(null)

const personaEntries = computed<[string, Template][]>(() => {
  const entries = Object.entries(configStore.getTemplates())
  const activeGlobal = configStore.isGlobalEnabled ? configStore.globalConfig?.template : ''
  return entries.sort(([a], [b]) => {
    if (a === activeGlobal) return -1
    if (b === activeGlobal) return 1
    return a.localeCompare(b)
  })
})

function isActiveGlobalPersona(name: string): boolean {
  return Boolean(configStore.isGlobalEnabled && configStore.globalConfig?.template === name)
}

function formatSpec(tpl: Template): string {
  const parts = [
    tpl.device || tpl.model || '',
    tpl.brand || tpl.manufacturer || '',
    tpl.android_version ? `Android ${tpl.android_version}` : '',
  ].filter(Boolean)
  return parts.join(' • ') || 'Custom hardware profile'
}

function formatTemplateLine(tpl: Template): string {
  const parts = [
    tpl.model || tpl.device || '',
    tpl.dpi ? `${tpl.dpi} DPI` : tpl.brand || '',
    tpl.android_version ? `Android ${tpl.android_version}` : '',
  ].filter(Boolean)
  return parts.join(' • ') || 'Custom template'
}

function templateAppCount(tpl: Template): number {
  return tpl.packages?.length || 0
}

function openCatalogForPersona(tab: 'curated' | 'catalog') {
  pickerInitialTab.value = tab
  pickerOpen.value = true
}

async function onDevicePicked(result: DevicePickResult) {
  if (result.source === 'saved') {
    openEditor(result.name, result.template)
    return
  }
  try {
    let key = result.name.trim() || 'New Persona'
    const existing = configStore.getTemplates()
    if (existing[key]) {
      let i = 2
      while (existing[`${key} (${i})`]) i += 1
      key = `${key} (${i})`
    }
    await configStore.setTemplate(key, result.template)
    showToast(`Saved "${key}"`, 'success')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to save persona', 'error')
  }
}

function openEditor(name: string, tpl: Template) {
  editingName.value = name
  editingTemplate.value = { ...tpl }
  editorOpen.value = true
}

async function activateGlobal(name: string) {
  try {
    await configStore.setGlobalFromTemplate(name)
    showToast(`Global Persona set to ${name}`, 'success')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to activate persona', 'error')
  }
}

async function deactivateGlobal() {
  try {
    await configStore.setGlobalEnabled(false)
    showToast('Global Persona paused (Per-App overrides still active)')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to deactivate', 'error')
  }
}

function exportPersona(name: string, tpl: Template) {
  try {
    const payload = JSON.stringify({ name, ...tpl }, null, 2)
    const blob = new Blob([payload], { type: 'application/json' })
    const url = globalThis.URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = `${name.replace(/[^a-zA-Z0-9_-]+/g, '_')}.persona`
    a.click()
    globalThis.URL.revokeObjectURL(url)
    showToast(`Exported ${name}.persona`, 'success')
  } catch {
    showToast('Export failed', 'error')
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
    let importedName =
      file.name.replace(/\.(persona|json|prop|txt|zip)$/i, '') || 'Imported Persona'
    let importedTpl: Template

    if (lower.endsWith('.zip')) {
      const buf = await file.arrayBuffer()
      const entries = await readZipEntries(buf)
      const res = convertZipEntriesToTemplate(entries)
      importedTpl = res.template
      if (res.name) importedName = res.name
    } else if (lower.endsWith('.persona') || lower.endsWith('.json')) {
      const parsed = JSON.parse(await file.text()) as Template & { name?: string }
      if (parsed.name) importedName = parsed.name
      const { name: _omit, ...rest } = parsed
      void _omit
      importedTpl = rest
    } else {
      const res = convertPropertyTextToTemplate(await file.text())
      importedTpl = res.template
      if (res.name) importedName = res.name
    }

    await configStore.setTemplate(importedName, importedTpl)
    showToast(`Imported "${importedName}"`, 'success')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Could not import file', 'error')
  } finally {
    target.value = ''
  }
}
</script>

<style scoped>
.id-panel {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.panel-hint {
  margin: 0;
  padding: 0 4px;
  color: var(--md-on-surface-variant);
}

.action-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.gen-btn {
  padding: 10px 20px;
}

.import-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 9px 14px;
  border-radius: 9999px;
  background: var(--md-surface-container-low);
  color: var(--md-on-surface);
  transition: background var(--dur-state) var(--ease-state);
}

.import-chip:active {
  background: var(--md-surface-container);
}

.import-ico {
  color: var(--md-primary);
}

.sr-hidden {
  display: none;
}

.persona-card {
  border-radius: 16px;
  background: var(--md-surface-container-low);
  border: 1px solid transparent;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.persona-card.is-active {
  background: var(--md-primary-container-soft);
  border-color: var(--md-primary);
}

.persona-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.persona-info {
  min-width: 0;
  flex: 1;
}

.persona-title-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.persona-name {
  margin: 0;
  color: var(--md-on-surface);
}

.active-badge {
  padding: 2px 10px;
  border-radius: 9999px;
  background: var(--md-success-container);
  color: var(--md-on-success-container);
  flex-shrink: 0;
}

.persona-spec {
  margin: 2px 0 0;
  color: var(--md-on-surface-variant);
}

.persona-card.is-active .persona-spec {
  color: var(--md-on-primary-container);
}

.export-icon-btn {
  width: 36px;
  height: 36px;
  border-radius: 9999px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--md-on-surface-variant);
  flex-shrink: 0;
  transition: background var(--dur-state) var(--ease-state);
}

.persona-card.is-active .export-icon-btn {
  color: var(--md-on-primary-container);
}

.export-icon-btn:active {
  background: var(--md-surface-container-high);
}

.persona-footer {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 8px;
}

.tpl-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.tpl-heading {
  color: var(--md-on-surface);
}

.tpl-card {
  border-radius: 16px;
  background: var(--md-surface-container-low);
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  cursor: pointer;
  transition: background var(--dur-state) var(--ease-state);
}

.tpl-card:active {
  background: var(--md-surface-container);
}

.tpl-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.tpl-name {
  margin: 0;
  color: var(--md-on-surface);
}

.apps-count-pill {
  padding: 2px 10px;
  border-radius: 9999px;
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
  flex-shrink: 0;
}

.tpl-spec {
  margin: 0;
  color: var(--md-on-surface-variant);
}

.id-empty {
  padding: 40px 16px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  text-align: center;
  color: var(--md-on-surface-variant);
}

.id-empty p {
  margin: 0;
  max-width: 280px;
}
</style>
