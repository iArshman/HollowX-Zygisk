<template>
  <M3Sheet v-model="open" title="Choose Device" subtitle="Saved · 16 Curated · 54,827 Certified">
    <M3Segmented v-model="tab" :options="tabOptions" />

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

    <div v-if="tab === 'catalog'" class="hx-chip-row">
      <button
        v-for="brand in quickBrands"
        :key="brand"
        type="button"
        class="hx-chip"
        :class="{ 'hx-chip--active': activeBrand === brand }"
        @click="toggleBrand(brand)"
      >
        {{ brand }}
      </button>
    </div>

    <!-- Saved Profiles Tab -->
    <div v-if="tab === 'saved'" class="picker-list">
      <div v-if="savedList.length === 0" class="picker-empty">
        No saved profiles yet. Pick from Curated or 54k Catalog.
      </div>
      <div v-else class="hx-group">
        <button
          v-for="item in savedList"
          :key="item.name"
          type="button"
          class="hx-row hx-row--clickable"
          @click="selectSaved(item.name, item.template)"
        >
          <div class="hx-row-icon hx-row-icon--primary">
            <Smartphone :size="19" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">{{ item.template.marketname || item.name }}</span>
            <span class="hx-row-sub mono">
              {{ item.template.brand || 'Unknown' }} ·
              {{ item.template.model || item.template.device || item.name }}
            </span>
          </div>
          <ChevronRight :size="18" class="hx-row-trail" />
        </button>
      </div>
    </div>

    <!-- 16 Curated Full-Fingerprint Flagships -->
    <div v-else-if="tab === 'curated'" class="picker-list">
      <div class="hx-group">
        <button
          v-for="preset in filteredCurated"
          :key="preset.id"
          type="button"
          class="hx-row hx-row--clickable"
          @click="selectPreset(preset)"
        >
          <div class="hx-row-icon hx-row-icon--primary">
            <Cpu :size="19" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">{{ preset.displayName }}</span>
            <span class="hx-row-sub mono">
              {{ preset.model }} · {{ preset.socModel || preset.device }} · Full Build
            </span>
          </div>
          <ChevronRight :size="18" class="hx-row-trail" />
        </button>
      </div>
    </div>

    <!-- 54,827 Guise Certified Google Play Catalog -->
    <div v-else class="picker-list">
      <div v-if="loadingCatalog" class="picker-empty">Loading 54,827 devices...</div>
      <div v-else-if="catalogResult.items.length === 0" class="picker-empty">
        No matching devices found.
      </div>
      <div v-else class="hx-group">
        <button
          v-for="(entry, idx) in catalogResult.items"
          :key="`${entry.brand}-${entry.model}-${entry.codename}-${idx}`"
          type="button"
          class="hx-row hx-row--clickable"
          @click="selectCatalogEntry(entry)"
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
          <ChevronRight :size="18" class="hx-row-trail" />
        </button>
      </div>
      <p v-if="!loadingCatalog && catalogResult.items.length > 0" class="picker-hint tabular">
        Showing {{ catalogResult.items.length }} of
        {{ catalogResult.totalMatches.toLocaleString() }} matches
      </p>
    </div>
  </M3Sheet>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ChevronRight, Cpu, Search, Smartphone, X } from '@lucide/vue'
import M3Sheet from './M3Sheet.vue'
import M3Segmented from './M3Segmented.vue'
import { useConfigStore } from '../../stores/config'
import {
  OFFLINE_DEVICE_PRESETS,
  presetToTemplate,
  type OfflineDevicePreset,
} from '../../utils/offlinePresets'
import {
  guiseDeviceToTemplate,
  loadGuiseDevicesPayload,
  searchGuiseDevices,
  type GuiseDeviceEntry,
} from '../../utils/guiseCatalogs'
import type { DeviceInfo, Template } from '../../types'

const props = defineProps<{
  modelValue: boolean
  initialTab?: 'saved' | 'curated' | 'catalog'
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  select: [payload: { device: DeviceInfo; templateName?: string; label: string }]
}>()

const configStore = useConfigStore()

const open = computed({
  get: () => props.modelValue,
  set: (v: boolean) => emit('update:modelValue', v),
})

const tab = ref<string>(props.initialTab || 'curated')
const query = ref('')
const activeBrand = ref('')
const loadingCatalog = ref(false)
const catalogPayload = ref<Awaited<ReturnType<typeof loadGuiseDevicesPayload>> | null>(null)

const tabOptions = [
  { value: 'saved', label: 'Saved' },
  { value: 'curated', label: 'Curated (16)' },
  { value: 'catalog', label: '54k Catalog' },
]

const quickBrands = [
  'Samsung',
  'Google',
  'Xiaomi',
  'OnePlus',
  'ASUS',
  'Nothing',
  'Sony',
  'OPPO',
  'vivo',
  'Motorola',
]

const searchPlaceholder = computed(() => {
  if (tab.value === 'saved') return 'Filter saved profiles...'
  if (tab.value === 'curated') return 'Filter flagship builds...'
  return 'Search 54,827 models, brands or codenames...'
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
      p.model.toLowerCase().includes(q) ||
      p.device.toLowerCase().includes(q) ||
      p.tier.toLowerCase().includes(q)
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

async function ensureCatalogLoaded() {
  if (catalogPayload.value || loadingCatalog.value) return
  loadingCatalog.value = true
  try {
    catalogPayload.value = await loadGuiseDevicesPayload()
  } finally {
    loadingCatalog.value = false
  }
}

watch(
  () => [open.value, tab.value],
  ([isOpen, activeTab]) => {
    if (isOpen && activeTab === 'catalog') {
      ensureCatalogLoaded()
    }
  }
)

watch(open, (isOpen) => {
  if (isOpen) {
    query.value = ''
    activeBrand.value = ''
    if (props.initialTab) tab.value = props.initialTab
  }
})

function toggleBrand(brand: string) {
  activeBrand.value = activeBrand.value === brand ? '' : brand
}

function stripTemplateExtras(tpl: Template): DeviceInfo {
  const { packages: _p, version: _v, version_code: _vc, author: _a, description: _d, ...rest } = tpl
  return { ...rest }
}

function selectSaved(name: string, tpl: Template) {
  emit('select', {
    device: stripTemplateExtras(tpl),
    templateName: name,
    label: tpl.marketname || tpl.model || name,
  })
  open.value = false
}

function selectPreset(preset: OfflineDevicePreset) {
  emit('select', {
    device: stripTemplateExtras(presetToTemplate(preset)),
    label: preset.displayName,
  })
  open.value = false
}

function selectCatalogEntry(entry: GuiseDeviceEntry) {
  const tpl = guiseDeviceToTemplate(entry)
  emit('select', {
    device: stripTemplateExtras(tpl),
    label: entry.marketingName || `${entry.brand} ${entry.model}`,
  })
  open.value = false
}
</script>

<style scoped>
.picker-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.picker-empty {
  padding: 36px 16px;
  text-align: center;
  font-size: 14px;
  color: var(--md-on-surface-muted);
}

.picker-hint {
  margin: 0;
  text-align: center;
  font-size: 12px;
  color: var(--md-on-surface-muted);
}
</style>
