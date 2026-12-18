<template>
  <M3Sheet
    :model-value="modelValue"
    :title="title || 'Choose a Phone'"
    subtitle="Your saved profiles, 16 ready-to-use flagships, or 54k+ models"
    full-height
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <M3Segmented v-model="sourceTab" :options="sourceTabs" />

    <div class="st-search-pill">
      <span class="material-symbols-outlined search-ico" style="font-size: 20px" aria-hidden="true">
        search
      </span>
      <input
        v-model="searchQuery"
        type="search"
        :placeholder="searchPlaceholder"
        autocomplete="off"
      />
      <button
        v-if="searchQuery"
        type="button"
        class="clear-btn"
        aria-label="Clear search"
        @click="searchQuery = ''"
      >
        <span class="material-symbols-outlined" style="font-size: 18px" aria-hidden="true">
          close
        </span>
      </button>
    </div>

    <!-- SAVED TEMPLATES -->
    <div v-if="sourceTab === 'saved'" class="picker-list">
      <div v-if="filteredSaved.length === 0" class="picker-empty">
        <M3ShapeBadge
          shape="cookie4"
          :size="56"
          bg="var(--md-primary-container)"
          fg="var(--md-on-primary-container)"
          animated
        >
          <span
            class="material-symbols-outlined is-filled"
            style="font-size: 26px"
            aria-hidden="true"
          >
            devices
          </span>
        </M3ShapeBadge>
        <p class="t-body-md">No saved profiles match your search.</p>
        <button
          type="button"
          class="st-pill-btn st-pill-btn--secondary"
          @click="sourceTab = 'curated'"
        >
          Browse Popular Phones
        </button>
      </div>

      <button
        v-for="[name, tpl] in filteredSaved"
        :key="name"
        type="button"
        class="picker-item"
        @click="selectSaved(name, tpl)"
      >
        <div class="picker-icon picker-icon--primary">
          <span class="material-symbols-outlined" style="font-size: 20px" aria-hidden="true">
            smartphone
          </span>
        </div>
        <div class="picker-info">
          <div class="t-title-sm picker-name truncate">{{ name }}</div>
          <div class="t-mono-sm picker-meta truncate">
            {{ [tpl.brand, tpl.model, tpl.device].filter(Boolean).join(' • ') || 'Custom profile' }}
          </div>
        </div>
        <span class="picker-tag t-label-md">
          {{ tpl.android_version ? `Android ${tpl.android_version}` : 'Saved' }}
        </span>
      </button>
    </div>

    <!-- CURATED 16 FLAGSHIPS -->
    <div v-else-if="sourceTab === 'curated'" class="picker-list">
      <button
        v-for="preset in filteredCurated"
        :key="preset.id"
        type="button"
        class="picker-item"
        @click="selectPreset(preset)"
      >
        <div class="picker-icon picker-icon--secondary">
          <span class="material-symbols-outlined" style="font-size: 20px" aria-hidden="true">
            verified
          </span>
        </div>
        <div class="picker-info">
          <div class="t-title-sm picker-name truncate">{{ preset.displayName }}</div>
          <div class="t-mono-sm picker-meta truncate">
            {{ preset.brand }} • {{ preset.model }} • Android {{ preset.androidVersion }}
          </div>
        </div>
        <span class="picker-tag picker-tag--success t-label-md">Complete</span>
      </button>
    </div>

    <!-- 54,827 CERTIFIED GOOGLE PLAY CATALOG -->
    <div v-else class="picker-catalog-wrap">
      <div v-if="catalogBrands.length > 0" class="st-chip-row">
        <button
          type="button"
          class="st-chip"
          :class="{ 'is-active': selectedBrand === '' }"
          @click="selectedBrand = ''"
        >
          All Brands
        </button>
        <button
          v-for="b in catalogBrands"
          :key="b"
          type="button"
          class="st-chip"
          :class="{ 'is-active': selectedBrand === b }"
          @click="selectedBrand = b"
        >
          {{ b }}
        </button>
      </div>

      <div v-if="catalogLoading" class="picker-empty">
        <M3LoadingIndicator :size="56" contained label="Loading 54,827 certified devices" />
        <p class="t-body-md">Loading 54,827 certified devices...</p>
      </div>

      <div v-else-if="catalogError" class="picker-empty">
        <M3ShapeBadge
          shape="sunny"
          :size="56"
          bg="var(--md-error-container)"
          fg="var(--md-on-error-container)"
        >
          <span
            class="material-symbols-outlined is-filled"
            style="font-size: 26px"
            aria-hidden="true"
          >
            error_outline
          </span>
        </M3ShapeBadge>
        <p class="t-body-md">{{ catalogError }}</p>
      </div>

      <template v-else>
        <div class="catalog-count t-body-sm">
          Showing {{ catalogResults.items.length }} of
          {{ catalogResults.totalMatches.toLocaleString() }} certified phones • Sets Brand &amp;
          Model (Popular flagships include full system specs)
        </div>
        <div class="picker-list">
          <button
            v-for="(entry, idx) in catalogResults.items"
            :key="`${entry.brand}-${entry.model}-${entry.codename}-${idx}`"
            type="button"
            class="picker-item"
            @click="selectCatalogEntry(entry)"
          >
            <div class="picker-icon">
              <span class="material-symbols-outlined" style="font-size: 20px" aria-hidden="true">
                phone_android
              </span>
            </div>
            <div class="picker-info">
              <div class="t-title-sm picker-name truncate">
                {{ entry.marketingName || entry.model }}
              </div>
              <div class="t-mono-sm picker-meta truncate">
                {{ entry.brand }} • {{ entry.model }}
              </div>
            </div>
            <span class="picker-tag t-label-md">Basic</span>
          </button>
        </div>
      </template>
    </div>
  </M3Sheet>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import M3Sheet from './M3Sheet.vue'
import M3Segmented, { type SegmentedOption } from './M3Segmented.vue'
import M3LoadingIndicator from './M3LoadingIndicator.vue'
import M3ShapeBadge from './M3ShapeBadge.vue'
import { useConfigStore } from '../../stores/config'
import type { Template } from '../../types'
import {
  OFFLINE_DEVICE_PRESETS,
  presetToTemplate,
  type OfflineDevicePreset,
} from '../../utils/offlinePresets'
import {
  getCatalogBrandChips,
  guiseDeviceToTemplate,
  guiseDeviceToTemplateKey,
  loadGuiseDevicesPayload,
  searchGuiseDevices,
  type GuiseDeviceEntry,
} from '../../utils/guiseCatalogs'

export interface DevicePickResult {
  source: 'saved' | 'curated' | 'catalog'
  name: string
  template: Template
}

const props = defineProps<{
  modelValue: boolean
  title?: string
  initialTab?: 'saved' | 'curated' | 'catalog'
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  select: [result: DevicePickResult]
}>()

const configStore = useConfigStore()

const sourceTab = ref<'saved' | 'curated' | 'catalog'>('curated')
const searchQuery = ref('')
const selectedBrand = ref('')

type DevicesPayload = Awaited<ReturnType<typeof loadGuiseDevicesPayload>>
const catalogPayload = ref<DevicesPayload | null>(null)
const catalogLoading = ref(false)
const catalogError = ref('')

const sourceTabs = computed<SegmentedOption[]>(() => [
  { value: 'saved', label: `Saved (${configStore.templateCount})` },
  { value: 'curated', label: 'Popular' },
  { value: 'catalog', label: 'All Models' },
])

const searchPlaceholder = computed(() => {
  if (sourceTab.value === 'saved') return 'Search saved profiles...'
  if (sourceTab.value === 'curated') return 'Search popular flagship phones...'
  return 'Search 54,827 phone models and brands...'
})

const filteredSaved = computed<[string, Template][]>(() => {
  const entries = Object.entries(configStore.getTemplates())
  const q = searchQuery.value.trim().toLowerCase()
  if (!q) return entries
  return entries.filter(([name, tpl]) => {
    const hay = `${name} ${tpl.brand || ''} ${tpl.model || ''} ${tpl.device || ''}`.toLowerCase()
    return hay.includes(q)
  })
})

const filteredCurated = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  if (!q) return OFFLINE_DEVICE_PRESETS
  return OFFLINE_DEVICE_PRESETS.filter((p) => {
    const hay = `${p.displayName} ${p.brand} ${p.model} ${p.device} ${p.socModel}`.toLowerCase()
    return hay.includes(q)
  })
})

const catalogBrands = computed(() => {
  if (!catalogPayload.value) return []
  return getCatalogBrandChips(catalogPayload.value)
})

const catalogResults = computed(() => {
  if (!catalogPayload.value) return { items: [] as GuiseDeviceEntry[], totalMatches: 0 }
  return searchGuiseDevices(catalogPayload.value, {
    query: searchQuery.value,
    brand: selectedBrand.value,
    limit: 60,
  })
})

async function ensureCatalogLoaded() {
  if (catalogPayload.value || catalogLoading.value) return
  catalogLoading.value = true
  catalogError.value = ''
  try {
    catalogPayload.value = await loadGuiseDevicesPayload()
  } catch (err) {
    catalogError.value = err instanceof Error ? err.message : 'Failed to load device catalog'
  } finally {
    catalogLoading.value = false
  }
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) {
      searchQuery.value = ''
      selectedBrand.value = ''
      if (props.initialTab) {
        sourceTab.value = props.initialTab
      } else {
        sourceTab.value = configStore.templateCount > 0 ? 'saved' : 'curated'
      }
      if (sourceTab.value === 'catalog') {
        void ensureCatalogLoaded()
      }
    }
  }
)

watch(sourceTab, (tab) => {
  if (tab === 'catalog') {
    void ensureCatalogLoaded()
  }
})

function selectSaved(name: string, tpl: Template) {
  emit('select', { source: 'saved', name, template: tpl })
  emit('update:modelValue', false)
}

function selectPreset(preset: OfflineDevicePreset) {
  emit('select', {
    source: 'curated',
    name: preset.displayName,
    template: presetToTemplate(preset),
  })
  emit('update:modelValue', false)
}

function selectCatalogEntry(entry: GuiseDeviceEntry) {
  emit('select', {
    source: 'catalog',
    name: entry.marketingName || guiseDeviceToTemplateKey(entry),
    template: guiseDeviceToTemplate(entry),
  })
  emit('update:modelValue', false)
}
</script>

<style scoped>
.search-ico {
  color: var(--md-on-surface-variant);
  flex-shrink: 0;
}

.clear-btn {
  width: 36px;
  height: 36px;
  border-radius: var(--md-shape-full);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--md-on-surface-variant);
}

.picker-catalog-wrap {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.catalog-count {
  color: var(--md-on-surface-variant);
  padding: 0 4px;
}

.picker-list {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.picker-item {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 13px 15px;
  border-radius: var(--md-shape-xs);
  background: var(--md-surface-container-low);
  text-align: left;
  transition:
    background var(--dur-state) var(--ease-state),
    border-radius var(--dur-spring-fast) var(--ease-spring-fast),
    transform var(--dur-spring-fast) var(--ease-spring-fast);
}

.picker-item:first-child {
  border-top-left-radius: var(--md-shape-lg);
  border-top-right-radius: var(--md-shape-lg);
}

.picker-item:last-child {
  border-bottom-left-radius: var(--md-shape-lg);
  border-bottom-right-radius: var(--md-shape-lg);
}

.picker-item:only-child {
  border-radius: var(--md-shape-lg);
}

.picker-item:hover {
  background: var(--md-surface-container);
}

.picker-item:active {
  background: var(--md-surface-container-high);
  border-radius: var(--md-shape-md);
  transform: scale(0.99);
}

.picker-icon {
  width: 42px;
  height: 42px;
  border-radius: 14px;
  background: var(--md-surface-container-high);
  color: var(--md-on-surface-variant);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.picker-icon--primary {
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
}

.picker-icon--secondary {
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
}

.picker-info {
  flex: 1;
  min-width: 0;
}

.picker-name {
  color: var(--md-on-surface);
}

.picker-meta {
  color: var(--md-on-surface-variant);
  margin-top: 2px;
}

.picker-tag {
  padding: 4px 10px;
  border-radius: var(--md-shape-full);
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
  flex-shrink: 0;
}

.picker-tag--success {
  background: var(--md-success-container);
  color: var(--md-on-success-container);
}

.picker-empty {
  padding: 36px 16px;
  border-radius: var(--md-shape-lg);
  background: var(--md-surface-container-low);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  color: var(--md-on-surface-variant);
  text-align: center;
}

.picker-empty p {
  margin: 0;
}
</style>
