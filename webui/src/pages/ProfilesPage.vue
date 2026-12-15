<template>
  <div class="hx-page">
    <header class="hx-top-bar">
      <h1 class="hx-page-title">{{ t('profiles.title') }}</h1>
      <div class="menu-wrap">
        <button
          type="button"
          class="hx-icon-btn"
          aria-label="Backup options"
          @click="transferOpen = true"
        >
          <MoreVertical :size="20" />
        </button>
      </div>
    </header>

    <M3Segmented v-model="activeTab" :options="tabOptions" />

    <div class="hx-search-bar">
      <Search :size="18" />
      <input
        v-model="query"
        type="search"
        :placeholder="searchPlaceholder"
        autocomplete="off"
        spellcheck="false"
      />
      <button v-if="query" type="button" class="hx-icon-btn" @click="query = ''">
        <X :size="16" />
      </button>
    </div>

    <!-- Saved Profiles Tab -->
    <template v-if="activeTab === 'mine'">
      <div v-if="savedList.length === 0" class="empty-state">
        <Layers :size="28" />
        <p>{{ t('profiles.empty') }}</p>
      </div>
      <div v-else class="hx-group">
        <div
          v-for="item in savedList"
          :key="item.name"
          class="hx-row hx-row--clickable"
          @click="openEdit(item.name, item.template)"
        >
          <div class="hx-row-icon hx-row-icon--primary">
            <Smartphone :size="19" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">{{ item.template.marketname || item.name }}</span>
            <span class="hx-row-sub mono">
              {{ item.template.brand || '—' }} ·
              {{ item.template.model || item.template.device || item.name }}
              <template v-if="(item.template.packages?.length || 0) > 0">
                · {{ item.template.packages?.length }} app(s)
              </template>
            </span>
          </div>
          <div class="row-actions" @click.stop>
            <button
              type="button"
              class="hx-btn hx-btn--tonal hx-btn--sm"
              @click="applySavedAsGlobal(item.name)"
            >
              Global
            </button>
            <button
              type="button"
              class="hx-icon-btn"
              aria-label="Delete profile"
              @click="confirmDelete(item.name)"
            >
              <Trash2 :size="17" />
            </button>
          </div>
        </div>
      </div>
    </template>

    <!-- 16 Curated Full-Fingerprint Flagships -->
    <template v-else-if="activeTab === 'curated'">
      <div class="hx-group">
        <div v-for="preset in filteredCurated" :key="preset.id" class="hx-row">
          <div class="hx-row-icon hx-row-icon--primary">
            <Cpu :size="19" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">{{ preset.displayName }}</span>
            <span class="hx-row-sub mono">
              {{ preset.model }} · {{ preset.socModel || preset.device }} · Full Fingerprint
            </span>
          </div>
          <div class="row-actions">
            <button
              type="button"
              class="hx-btn hx-btn--tonal hx-btn--sm"
              @click="savePreset(preset)"
            >
              Save
            </button>
            <button
              type="button"
              class="hx-btn hx-btn--filled hx-btn--sm"
              @click="setPresetGlobal(preset)"
            >
              Global
            </button>
          </div>
        </div>
      </div>
    </template>

    <!-- 54,827 Guise Certified Google Play Catalog -->
    <template v-else>
      <div class="hx-chip-row">
        <button
          v-for="brand in quickBrands"
          :key="brand"
          type="button"
          class="hx-chip"
          :class="{ 'hx-chip--active': activeBrand === brand }"
          @click="activeBrand = activeBrand === brand ? '' : brand"
        >
          {{ brand }}
        </button>
      </div>

      <div v-if="loadingCatalog" class="empty-state">
        <p>Loading 54,827 certified Android devices...</p>
      </div>
      <div v-else-if="catalogResult.items.length === 0" class="empty-state">
        <p>No matching devices found.</p>
      </div>
      <div v-else class="hx-group">
        <div
          v-for="(entry, idx) in catalogResult.items"
          :key="`${entry.brand}-${entry.model}-${entry.codename}-${idx}`"
          class="hx-row"
        >
          <div class="hx-row-icon">
            <Smartphone :size="19" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">{{ entry.marketingName || entry.model }}</span>
            <span class="hx-row-sub mono">
              {{ entry.brand }} · {{ entry.model }} · {{ entry.codename }}
            </span>
          </div>
          <div class="row-actions">
            <button
              type="button"
              class="hx-btn hx-btn--tonal hx-btn--sm"
              @click="saveCatalogEntry(entry)"
            >
              Save
            </button>
            <button
              type="button"
              class="hx-btn hx-btn--filled hx-btn--sm"
              @click="setCatalogGlobal(entry)"
            >
              Global
            </button>
          </div>
        </div>
      </div>
    </template>

    <!-- Single Material 3 FAB (+ New Profile) -->
    <button
      v-if="activeTab === 'mine'"
      type="button"
      class="m3-fab"
      aria-label="New Profile"
      @click="openCreate"
    >
      <Plus :size="24" />
    </button>

    <!-- Profile Editor Sheet -->
    <ProfileEditorSheet
      v-model="editorOpen"
      :edit-name="editingName"
      :initial-template="editingTemplate"
    />

    <!-- Backup / Transfer Sheet -->
    <M3Sheet
      v-model="transferOpen"
      title="Profile Backup"
      subtitle="Import or export TOML profiles"
    >
      <div class="hx-field">
        <span class="hx-field-label">TOML Backup Data</span>
        <textarea
          v-model="transferText"
          class="hx-textarea mono transfer-area"
          placeholder="Paste [templates.*] TOML here to import, or tap Export Current below..."
        />
      </div>
      <template #footer>
        <button type="button" class="hx-btn hx-btn--tonal" @click="handleExport">
          Export Current
        </button>
        <button type="button" class="hx-btn hx-btn--filled" @click="handleImport">
          Import TOML
        </button>
      </template>
    </M3Sheet>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Cpu, Layers, MoreVertical, Plus, Search, Smartphone, Trash2, X } from '@lucide/vue'
import { parse as parseToml, stringify as stringifyToml } from 'smol-toml'
import M3Segmented from '../components/m3/M3Segmented.vue'
import M3Sheet from '../components/m3/M3Sheet.vue'
import ProfileEditorSheet from '../components/sheets/ProfileEditorSheet.vue'
import { useConfigStore } from '../stores/config'
import {
  OFFLINE_DEVICE_PRESETS,
  presetToTemplate,
  type OfflineDevicePreset,
} from '../utils/offlinePresets'
import {
  guiseDeviceToTemplate,
  guiseDeviceToTemplateKey,
  loadGuiseDevicesPayload,
  searchGuiseDevices,
  type GuiseDeviceEntry,
} from '../utils/guiseCatalogs'
import { sanitizeTemplate } from '../utils/config'
import { showToast } from '../utils/toast'
import { useI18n } from '../utils/i18n'
import type { Template } from '../types'

const { t } = useI18n()
const configStore = useConfigStore()

const activeTab = ref('mine')
const query = ref('')
const activeBrand = ref('')
const loadingCatalog = ref(false)
const catalogPayload = ref<Awaited<ReturnType<typeof loadGuiseDevicesPayload>> | null>(null)

const editorOpen = ref(false)
const editingName = ref<string | null>(null)
const editingTemplate = ref<Template | null>(null)

const transferOpen = ref(false)
const transferText = ref('')

const tabOptions = computed(() => [
  { value: 'mine', label: t('profiles.tab.mine') },
  { value: 'curated', label: t('profiles.tab.curated') },
  { value: 'catalog', label: t('profiles.tab.catalog') },
])

const quickBrands = ['Samsung', 'Google', 'Xiaomi', 'OnePlus', 'ASUS', 'Nothing', 'Sony', 'OPPO']

const searchPlaceholder = computed(() => {
  if (activeTab.value === 'mine') return 'Search saved profiles...'
  if (activeTab.value === 'curated') return 'Filter 16 flagship builds...'
  return t('profiles.search_catalog')
})

const savedList = computed(() => {
  const templates = configStore.getTemplates()
  const q = query.value.trim().toLowerCase()
  return Object.entries(templates)
    .map(([name, template]) => ({ name, template }))
    .filter(({ name, template }) => {
      if (!q) return true
      return (
        name.toLowerCase().includes(q) ||
        (template.brand || '').toLowerCase().includes(q) ||
        (template.model || '').toLowerCase().includes(q) ||
        (template.marketname || '').toLowerCase().includes(q)
      )
    })
})

const filteredCurated = computed(() => {
  const q = query.value.trim().toLowerCase()
  if (!q) return OFFLINE_DEVICE_PRESETS
  return OFFLINE_DEVICE_PRESETS.filter(
    (p) =>
      p.displayName.toLowerCase().includes(q) ||
      p.brand.toLowerCase().includes(q) ||
      p.model.toLowerCase().includes(q)
  )
})

const catalogResult = computed(() => {
  if (!catalogPayload.value) return { items: [] as GuiseDeviceEntry[], totalMatches: 0 }
  return searchGuiseDevices(catalogPayload.value, {
    query: query.value,
    brand: activeBrand.value || undefined,
    limit: 60,
  })
})

watch(activeTab, async (tab) => {
  if (tab === 'catalog' && !catalogPayload.value && !loadingCatalog.value) {
    loadingCatalog.value = true
    try {
      catalogPayload.value = await loadGuiseDevicesPayload()
    } finally {
      loadingCatalog.value = false
    }
  }
})

function openCreate() {
  editingName.value = null
  editingTemplate.value = null
  editorOpen.value = true
}

function openEdit(name: string, tpl: Template) {
  editingName.value = name
  editingTemplate.value = tpl
  editorOpen.value = true
}

async function applySavedAsGlobal(name: string) {
  await configStore.setGlobalFromTemplate(name)
  showToast(`Global profile set to "${name}"`, 'success')
}

async function confirmDelete(name: string) {
  await configStore.deleteTemplate(name)
  showToast(`Deleted "${name}"`)
}

async function savePreset(preset: OfflineDevicePreset) {
  await configStore.setTemplate(preset.id, presetToTemplate(preset))
  showToast(`Saved "${preset.displayName}"`, 'success')
}

async function setPresetGlobal(preset: OfflineDevicePreset) {
  await configStore.setGlobalConfig({
    ...presetToTemplate(preset),
    enabled: true,
    exclude_packages: configStore.globalExcludedPackages,
  })
  showToast(`Global profile set to ${preset.displayName}`, 'success')
}

async function saveCatalogEntry(entry: GuiseDeviceEntry) {
  const key = guiseDeviceToTemplateKey(entry)
  const tpl = guiseDeviceToTemplate(entry)
  await configStore.setTemplate(key, tpl)
  showToast(`Saved ${entry.marketingName || entry.model}`, 'success')
}

async function setCatalogGlobal(entry: GuiseDeviceEntry) {
  const tpl = guiseDeviceToTemplate(entry)
  await configStore.setGlobalConfig({
    ...tpl,
    enabled: true,
    exclude_packages: configStore.globalExcludedPackages,
  })
  showToast(`Global profile set to ${entry.marketingName || entry.model}`, 'success')
}

function handleExport() {
  const templates = configStore.getTemplates()
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  transferText.value = stringifyToml({ templates } as any)
  if (navigator.clipboard?.writeText) {
    navigator.clipboard.writeText(transferText.value).catch(() => {})
  }
  showToast('Exported & copied to clipboard', 'success')
}

async function handleImport() {
  const raw = transferText.value.trim()
  if (!raw) return
  try {
    const parsed = parseToml(raw) as Record<string, unknown>
    const source = (parsed.templates || parsed) as Record<string, unknown>
    let count = 0
    for (const [key, val] of Object.entries(source)) {
      if (val && typeof val === 'object') {
        await configStore.setTemplate(key, sanitizeTemplate(val))
        count += 1
      }
    }
    showToast(`Imported ${count} profile(s)`, 'success')
    transferOpen.value = false
  } catch {
    showToast('Invalid TOML format', 'error')
  }
}
</script>

<style scoped>
.row-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.empty-state {
  padding: 52px 24px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  color: var(--md-on-surface-muted);
  text-align: center;
}

.empty-state p {
  margin: 0;
  font-size: 14px;
}

.m3-fab {
  position: fixed;
  right: 18px;
  bottom: calc(var(--nav-height) + var(--safe-bottom) + 18px);
  width: 56px;
  height: 56px;
  border-radius: 18px;
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
  display: flex;
  align-items: center;
  justify-content: center;
  box-shadow: 0 6px 18px rgba(0, 0, 0, 0.22);
  z-index: 40;
  transition: transform 180ms var(--ease-emphasized);
}

.m3-fab:active {
  transform: scale(0.93);
}

.transfer-area {
  min-height: 200px;
}
</style>
