<!--
  SPDX-License-Identifier: GPL-3.0-or-later
  Copyright (c) 2025-2026 Seyud
  Device Faker: https://github.com/Seyud/device_faker
  54,827 offline device records sourced from Guise (https://github.com/Lecheeel/Guise, Apache-2.0, Lecheeel)
-->
<template>
  <el-dialog
    :model-value="modelValue"
    :title="t('templates.vault.title')"
    width="92%"
    :append-to-body="true"
    class="vault-dialog"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <div class="vault-body">
      <!-- Mode Switcher: Curated Fingerprints vs Full Guise 54,827 Catalog -->
      <div class="mode-tabs" role="tablist">
        <button
          type="button"
          class="tier-tab"
          :class="{ active: catalogMode === 'curated' }"
          @click="catalogMode = 'curated'"
        >
          {{ t('templates.vault.mode_curated') }}
        </button>
        <button
          type="button"
          class="tier-tab"
          :class="{ active: catalogMode === 'guise' }"
          @click="switchToGuiseCatalog"
        >
          {{ t('templates.vault.mode_guise') }}
        </button>
      </div>

      <!-- Curated Full-Fingerprint Presets -->
      <template v-if="catalogMode === 'curated'">
        <p class="vault-subtitle">{{ t('templates.vault.subtitle') }}</p>

        <div class="vault-controls">
          <el-input
            v-model="query"
            clearable
            :placeholder="t('templates.vault.search_placeholder')"
            class="vault-search"
          />
          <button class="m3-tonal-btn compact-btn" type="button" @click="importRandomCurated">
            <Shuffle :size="16" />
            {{ t('templates.vault.btn_random') }}
          </button>
        </div>

        <div class="tier-tabs" role="tablist">
          <button
            v-for="tab in tierTabs"
            :key="tab.id"
            type="button"
            class="tier-tab"
            :class="{ active: activeTier === tab.id }"
            @click="activeTier = tab.id"
          >
            {{ tab.label }}
          </button>
        </div>

        <div class="preset-grid">
          <div v-for="preset in filteredPresets" :key="preset.id" class="preset-card">
            <div class="preset-main">
              <div class="preset-name">{{ preset.displayName }}</div>
              <div class="preset-meta">
                <span>{{ preset.manufacturer }}</span>
                <span aria-hidden="true">·</span>
                <span>{{ preset.socModel }}</span>
                <span aria-hidden="true">·</span>
                <span class="mono-tabular">Android {{ preset.androidVersion }}</span>
              </div>
              <div class="preset-fp mono-tabular">{{ preset.fingerprint }}</div>
            </div>
            <button class="m3-filled-btn compact-btn" type="button" @click="importPreset(preset)">
              <Plus :size="16" />
              {{
                existingIds.has(preset.id)
                  ? t('templates.vault.btn_overwrite')
                  : t('templates.vault.btn_add')
              }}
            </button>
          </div>
        </div>
      </template>

      <!-- Full Guise 54,827 Offline Device Catalog -->
      <template v-else>
        <p class="vault-subtitle">{{ t('templates.vault.guise_subtitle') }}</p>

        <div class="vault-controls">
          <el-input
            v-model="guiseQuery"
            clearable
            :placeholder="t('templates.vault.guise_search_placeholder')"
            class="vault-search"
          />
          <el-select
            v-model="guiseBrand"
            filterable
            clearable
            :placeholder="t('templates.vault.guise_brand_placeholder')"
            class="brand-select"
          >
            <el-option v-for="b in popularBrands" :key="b" :label="b" :value="b" />
          </el-select>
          <button
            class="m3-tonal-btn compact-btn"
            type="button"
            :disabled="guiseLoading"
            @click="importRandomGuise"
          >
            <Shuffle :size="16" />
            {{ t('templates.vault.btn_random') }}
          </button>
        </div>

        <div class="catalog-stats mono-tabular">
          <span v-if="guiseLoading">{{ t('common.loading') }}</span>
          <span v-else>
            {{
              t('templates.vault.guise_match_stats', {
                shown: guiseSearchResult.items.length,
                total: guiseSearchResult.totalMatches,
              })
            }}
          </span>
        </div>

        <div class="preset-grid">
          <div
            v-for="entry in guiseSearchResult.items"
            :key="`${entry.brand}|${entry.model}|${entry.codename}`"
            class="preset-card"
          >
            <div class="preset-main">
              <div class="preset-name">{{ entry.brand }} {{ entry.marketingName }}</div>
              <div class="preset-meta mono-tabular">
                <span>{{ entry.model }}</span>
                <span aria-hidden="true">·</span>
                <span>{{ entry.codename }}</span>
              </div>
            </div>
            <button
              class="m3-filled-btn compact-btn"
              type="button"
              @click="importGuiseDevice(entry)"
            >
              <Plus :size="16" />
              {{ t('templates.vault.btn_add') }}
            </button>
          </div>
        </div>
      </template>
    </div>
  </el-dialog>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus, Shuffle } from '@lucide/vue'
import { toast } from 'kernelsu-alt'
import { useConfigStore } from '../../stores/config'
import { useI18n } from '../../utils/i18n'
import {
  OFFLINE_DEVICE_PRESETS,
  pickRandomPreset,
  presetToTemplate,
  type OfflineDevicePreset,
  type PresetTier,
} from '../../utils/offlinePresets'
import {
  guiseDeviceToTemplate,
  guiseDeviceToTemplateKey,
  loadGuiseDevicesPayload,
  pickRandomGuiseDevice,
  searchGuiseDevices,
  type GuiseDeviceEntry,
} from '../../utils/guiseCatalogs'

defineProps<{
  modelValue: boolean
}>()

const emit = defineEmits<{
  'update:modelValue': [boolean]
  imported: [string]
}>()

const configStore = useConfigStore()
const { t } = useI18n()

const catalogMode = ref<'curated' | 'guise'>('curated')
const query = ref('')
const activeTier = ref<PresetTier | 'all'>('all')

const guiseLoading = ref(false)
const guiseQuery = ref('')
const guiseBrand = ref('')
const guisePayload = ref<{ b: string[]; r: [number, string, string, string][] } | null>(null)

const POPULAR_BRANDS = [
  'Samsung',
  'Google',
  'Xiaomi',
  'Redmi',
  'OnePlus',
  'OPPO',
  'vivo',
  'realme',
  'ASUS',
  'Motorola',
  'Sony',
  'Nothing',
  'HONOR',
  'HUAWEI',
  'Lenovo',
  'ZTE',
  'Nubia',
  'Nokia',
  'TCL',
]

const popularBrands = computed(() => {
  if (!guisePayload.value) return POPULAR_BRANDS
  const avail = new Set(guisePayload.value.b)
  const prioritized = POPULAR_BRANDS.filter((b) => avail.has(b))
  const rest = guisePayload.value.b.filter((b) => !prioritized.includes(b)).slice(0, 180)
  return [...prioritized, ...rest]
})

const tierTabs = computed(() => [
  { id: 'all' as const, label: t('templates.vault.tier_all') },
  { id: 'flagship' as const, label: t('templates.vault.tier_flagship') },
  { id: 'gaming' as const, label: t('templates.vault.tier_gaming') },
  { id: 'midrange' as const, label: t('templates.vault.tier_midrange') },
])

const existingIds = computed(() => new Set(Object.keys(configStore.config.templates || {})))

const filteredPresets = computed(() => {
  const q = query.value.trim().toLowerCase()
  return OFFLINE_DEVICE_PRESETS.filter((p) => {
    if (activeTier.value !== 'all' && p.tier !== activeTier.value) return false
    if (!q) return true
    return (
      p.displayName.toLowerCase().includes(q) ||
      p.manufacturer.toLowerCase().includes(q) ||
      p.model.toLowerCase().includes(q) ||
      p.socModel.toLowerCase().includes(q)
    )
  })
})

const guiseSearchResult = computed(() => {
  if (!guisePayload.value) {
    return { items: [] as GuiseDeviceEntry[], totalMatches: 0 }
  }
  return searchGuiseDevices(guisePayload.value, {
    query: guiseQuery.value,
    brand: guiseBrand.value,
    limit: 60,
  })
})

async function switchToGuiseCatalog() {
  catalogMode.value = 'guise'
  if (guisePayload.value || guiseLoading.value) return
  guiseLoading.value = true
  try {
    guisePayload.value = await loadGuiseDevicesPayload()
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  } finally {
    guiseLoading.value = false
  }
}

async function importPreset(preset: OfflineDevicePreset) {
  try {
    const tpl = presetToTemplate(preset)
    configStore.setTemplate(preset.id, tpl)
    await configStore.saveConfig()
    toast(t('templates.vault.imported_toast', { name: preset.displayName }))
    emit('imported', preset.id)
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  }
}

async function importRandomCurated() {
  const chosen = pickRandomPreset(activeTier.value)
  await importPreset(chosen)
}

async function importGuiseDevice(entry: GuiseDeviceEntry) {
  try {
    const key = guiseDeviceToTemplateKey(entry)
    const tpl = guiseDeviceToTemplate(entry)
    configStore.setTemplate(key, tpl)
    await configStore.saveConfig()
    toast(t('templates.vault.imported_toast', { name: `${entry.brand} ${entry.marketingName}` }))
    emit('imported', key)
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  }
}

async function importRandomGuise() {
  if (!guisePayload.value) return
  const chosen = pickRandomGuiseDevice(guisePayload.value, {
    query: guiseQuery.value,
    brand: guiseBrand.value,
  })
  if (!chosen) return
  await importGuiseDevice(chosen)
}
</script>

<style scoped>
.vault-body {
  display: flex;
  flex-direction: column;
  gap: 0.875rem;
}

.vault-subtitle {
  font-size: 0.875rem;
  color: var(--text-secondary);
  line-height: 1.45;
}

.vault-controls {
  display: flex;
  align-items: center;
  gap: 0.625rem;
  flex-wrap: wrap;
}

.vault-search {
  flex: 1;
  min-width: 170px;
}

.brand-select {
  width: 150px;
}

.mode-tabs,
.tier-tabs {
  display: flex;
  align-items: center;
  gap: 0.25rem;
  padding: 0.25rem;
  border-radius: var(--radius-pill);
  background: var(--surface-muted);
  overflow-x: auto;
}

.tier-tab {
  flex: 1 0 auto;
  min-height: 36px;
  padding: 0 0.875rem;
  border: none;
  border-radius: var(--radius-pill);
  background: transparent;
  color: var(--text-secondary);
  font-size: 0.8125rem;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
  transition:
    background-color 180ms var(--md-ease-emphasized),
    color 180ms ease;
}

.tier-tab.active {
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
}

.catalog-stats {
  font-size: 0.75rem;
  color: var(--text-secondary);
}

.preset-grid {
  display: flex;
  flex-direction: column;
  gap: 0.625rem;
  max-height: 50vh;
  overflow-y: auto;
  padding-right: 0.125rem;
}

.preset-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 0.875rem 1rem;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
  border: 1px solid var(--border);
}

.preset-main {
  display: flex;
  flex-direction: column;
  gap: 0.2rem;
  min-width: 0;
  flex: 1;
}

.preset-name {
  font-size: 0.9375rem;
  font-weight: 600;
  color: var(--text);
}

.preset-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 0.375rem;
  font-size: 0.75rem;
  color: var(--text-secondary);
}

.preset-fp {
  font-size: 0.7rem;
  color: var(--text-secondary);
  opacity: 0.8;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.compact-btn {
  min-height: 38px;
  padding: 0 0.875rem;
  font-size: 0.8125rem;
  flex-shrink: 0;
}
</style>
