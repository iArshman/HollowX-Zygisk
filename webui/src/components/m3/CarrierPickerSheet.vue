<template>
  <M3Sheet
    v-model="open"
    title="Carrier, SIM & Region"
    subtitle="1,670 Global Operators · Auto Timezone & Locale"
  >
    <div class="hx-section-label">Quick Regions</div>
    <div class="region-grid">
      <button
        v-for="preset in REGION_QUICK_PRESETS"
        :key="preset.id"
        type="button"
        class="region-tile"
        @click="pickRegion(preset)"
      >
        <span class="region-code mono">{{ preset.country.toUpperCase() }}</span>
        <span class="region-name">{{ preset.carrierName }}</span>
        <span class="region-tz">{{ preset.locale }}</span>
      </button>
    </div>

    <div class="hx-section-label">All Global Carriers (1,670)</div>
    <div class="hx-search-bar">
      <Search :size="18" />
      <input
        v-model="query"
        type="search"
        placeholder="Search carrier, country ISO, or PLMN (e.g. T-Mobile, 310260)..."
        autocomplete="off"
      />
      <button v-if="query" type="button" class="hx-icon-btn" @click="query = ''">
        <X :size="16" />
      </button>
    </div>

    <div v-if="loading" class="picker-empty">Loading global carrier directory...</div>
    <div v-else-if="filtered.length === 0" class="picker-empty">No matching carriers found.</div>
    <div v-else class="hx-group">
      <button
        v-for="op in filtered"
        :key="`${op.country}:${op.plmn}:${op.name}`"
        type="button"
        class="hx-row hx-row--clickable"
        @click="pickOperator(op)"
      >
        <div class="hx-row-icon">
          <Radio :size="18" />
        </div>
        <div class="hx-row-body">
          <span class="hx-row-title">{{ op.name }}</span>
          <span class="hx-row-sub mono">
            {{ op.country.toUpperCase() }} · PLMN {{ op.plmn }} · {{ countryTz(op.country).locale }}
          </span>
        </div>
        <ChevronRight :size="18" class="hx-row-trail" />
      </button>
    </div>
  </M3Sheet>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ChevronRight, Radio, Search, X } from '@lucide/vue'
import M3Sheet from './M3Sheet.vue'
import {
  COUNTRY_LOCALE_TZ,
  REGION_QUICK_PRESETS,
  loadGuiseOperators,
  type GuiseOperatorEntry,
  type RegionQuickPreset,
} from '../../utils/guiseCatalogs'

export interface CarrierSelection {
  carrierName: string
  plmn: string
  country: string
  timezone: string
  locale: string
}

const props = defineProps<{ modelValue: boolean }>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  select: [selection: CarrierSelection]
}>()

const open = computed({
  get: () => props.modelValue,
  set: (v: boolean) => emit('update:modelValue', v),
})

const query = ref('')
const loading = ref(false)
const operators = ref<GuiseOperatorEntry[]>([])

const filtered = computed(() => {
  const q = query.value.trim().toLowerCase()
  if (!q) return operators.value.slice(0, 60)
  return operators.value
    .filter(
      (op) =>
        op.name.toLowerCase().includes(q) ||
        op.country.toLowerCase().includes(q) ||
        op.plmn.includes(q)
    )
    .slice(0, 60)
})

function countryTz(iso: string) {
  return (
    COUNTRY_LOCALE_TZ[iso.toLowerCase()] || {
      timezone: 'UTC',
      locale: 'en-US',
      label: iso.toUpperCase(),
    }
  )
}

watch(open, async (isOpen) => {
  if (!isOpen) return
  query.value = ''
  if (operators.value.length > 0 || loading.value) return
  loading.value = true
  try {
    operators.value = await loadGuiseOperators()
  } finally {
    loading.value = false
  }
})

function pickRegion(preset: RegionQuickPreset) {
  emit('select', {
    carrierName: preset.carrierName,
    plmn: preset.plmn,
    country: preset.country,
    timezone: preset.timezone,
    locale: preset.locale,
  })
  open.value = false
}

function pickOperator(op: GuiseOperatorEntry) {
  const meta = countryTz(op.country)
  emit('select', {
    carrierName: op.name,
    plmn: op.plmn,
    country: op.country.toLowerCase(),
    timezone: meta.timezone,
    locale: meta.locale,
  })
  open.value = false
}
</script>

<style scoped>
.region-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.region-tile {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 2px;
  padding: 12px 14px;
  border-radius: var(--r-md);
  background: var(--md-surface-container-low);
  border: 1px solid var(--md-outline-variant);
  text-align: left;
  transition:
    background 150ms ease,
    transform 150ms var(--ease-emphasized);
}

.region-tile:active {
  background: var(--md-secondary-container);
  transform: scale(0.98);
}

.region-code {
  font-size: 11px;
  font-weight: 700;
  color: var(--md-primary);
}

.region-name {
  font-size: 14px;
  font-weight: 600;
  color: var(--md-on-surface);
}

.region-tz {
  font-size: 12px;
  color: var(--md-on-surface-muted);
}

.picker-empty {
  padding: 28px 16px;
  text-align: center;
  font-size: 14px;
  color: var(--md-on-surface-muted);
}
</style>
