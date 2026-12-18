<template>
  <M3Sheet
    :model-value="modelValue"
    title="Carrier &amp; Region"
    subtitle="Match mobile network, country, language &amp; timezone"
    full-height
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <section class="cp-section">
      <div class="t-label-md cp-label">POPULAR REGIONS</div>
      <div class="cp-region-grid">
        <button
          v-for="reg in REGION_QUICK_PRESETS"
          :key="reg.id"
          type="button"
          class="cp-region-card"
          @click="pickQuickRegion(reg)"
        >
          <span class="t-title-sm cp-region-title truncate">{{ reg.label }}</span>
          <span class="t-mono-sm cp-region-sub truncate"
            >{{ reg.carrierName }} • {{ reg.country.toUpperCase() }}</span
          >
        </button>
      </div>
    </section>

    <section class="cp-section">
      <div class="t-label-md cp-label">ALL CARRIERS (1,670)</div>
      <div class="st-search-pill">
        <span class="material-symbols-outlined search-ico" style="font-size: 20px">search</span>
        <input
          v-model="searchQuery"
          type="search"
          placeholder="Search Verizon, Jio, Jazz, Vodafone, country..."
          autocomplete="off"
        />
      </div>

      <div v-if="loading" class="cp-empty t-body-md">
        <M3LoadingIndicator :size="52" contained label="Loading carriers" />
        <span>Loading 1,670 carriers...</span>
      </div>
      <div v-else-if="loadError" class="cp-empty t-body-md">{{ loadError }}</div>
      <div v-else class="cp-list">
        <button
          v-for="(op, idx) in filteredOperators"
          :key="`${op.plmn}-${op.name}-${idx}`"
          type="button"
          class="cp-op-row"
          @click="pickOperator(op)"
        >
          <div class="cp-op-info">
            <div class="t-title-sm cp-op-name truncate">{{ op.name }}</div>
            <div class="t-mono-sm cp-op-meta truncate">
              {{ op.country.toUpperCase() }} •
              {{ COUNTRY_LOCALE_TZ[op.country.toLowerCase()]?.locale || 'en-US' }}
            </div>
          </div>
          <span class="cp-iso-badge t-mono-sm">{{ op.country.toUpperCase() }}</span>
        </button>
      </div>
    </section>
  </M3Sheet>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import M3Sheet from './M3Sheet.vue'
import M3LoadingIndicator from './M3LoadingIndicator.vue'
import type { CarrierState } from '../../utils/carrierProps'
import {
  COUNTRY_LOCALE_TZ,
  loadGuiseOperators,
  REGION_QUICK_PRESETS,
  type GuiseOperatorEntry,
  type RegionQuickPreset,
} from '../../utils/guiseCatalogs'

const props = defineProps<{ modelValue: boolean }>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  select: [state: CarrierState]
}>()

const operators = ref<GuiseOperatorEntry[]>([])
const loading = ref(false)
const loadError = ref('')
const searchQuery = ref('')

const filteredOperators = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  const list = q
    ? operators.value.filter(
        (op) =>
          op.name.toLowerCase().includes(q) ||
          op.plmn.toLowerCase().includes(q) ||
          op.country.toLowerCase().includes(q)
      )
    : operators.value
  return list.slice(0, 80)
})

watch(
  () => props.modelValue,
  async (open) => {
    if (!open) return
    searchQuery.value = ''
    if (operators.value.length > 0 || loading.value) return
    loading.value = true
    loadError.value = ''
    try {
      operators.value = await loadGuiseOperators()
    } catch (err) {
      loadError.value = err instanceof Error ? err.message : 'Failed to load carrier catalog'
    } finally {
      loading.value = false
    }
  }
)

function pickQuickRegion(reg: RegionQuickPreset) {
  emit('select', {
    carrierName: reg.carrierName,
    plmn: reg.plmn,
    country: reg.country.toLowerCase(),
    timezone: reg.timezone,
    locale: reg.locale,
  })
  emit('update:modelValue', false)
}

function pickOperator(op: GuiseOperatorEntry) {
  const iso = op.country.toLowerCase()
  const fallback = COUNTRY_LOCALE_TZ[iso]
  emit('select', {
    carrierName: op.name,
    plmn: op.plmn,
    country: iso,
    timezone: fallback?.timezone || '',
    locale: fallback?.locale || '',
  })
  emit('update:modelValue', false)
}
</script>

<style scoped>
.cp-section {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.cp-label {
  color: var(--md-primary);
  padding: 0 6px;
}

.cp-region-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.cp-region-card {
  border-radius: var(--md-shape-md);
  background: var(--md-surface-container-low);
  border: 1px solid var(--md-outline-subtle);
  padding: 13px 14px;
  display: flex;
  flex-direction: column;
  gap: 3px;
  text-align: left;
  transition:
    background var(--dur-state) var(--ease-state),
    border-radius var(--dur-spring) var(--ease-spring),
    transform var(--dur-spring-fast) var(--ease-spring-fast);
}

.cp-region-card:hover {
  background: var(--md-surface-container);
}

.cp-region-card:active {
  background: var(--md-secondary-container);
  border-radius: var(--md-shape-lg);
  transform: scale(0.96);
}

.cp-region-title {
  color: var(--md-on-surface);
}

.cp-region-sub {
  color: var(--md-on-surface-variant);
}

.search-ico {
  color: var(--md-on-surface-variant);
  flex-shrink: 0;
}

.cp-list {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.cp-op-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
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

.cp-op-row:first-child {
  border-top-left-radius: var(--md-shape-lg);
  border-top-right-radius: var(--md-shape-lg);
}

.cp-op-row:last-child {
  border-bottom-left-radius: var(--md-shape-lg);
  border-bottom-right-radius: var(--md-shape-lg);
}

.cp-op-row:only-child {
  border-radius: var(--md-shape-lg);
}

.cp-op-row:hover {
  background: var(--md-surface-container);
}

.cp-op-row:active {
  background: var(--md-surface-container-high);
  border-radius: var(--md-shape-md);
  transform: scale(0.99);
}

.cp-op-info {
  flex: 1;
  min-width: 0;
}

.cp-op-name {
  color: var(--md-on-surface);
}

.cp-op-meta {
  color: var(--md-on-surface-variant);
  margin-top: 2px;
}

.cp-iso-badge {
  padding: 4px 10px;
  border-radius: var(--md-shape-full);
  background: var(--md-secondary-container);
  color: var(--md-on-secondary-container);
  flex-shrink: 0;
}

.cp-empty {
  padding: 32px 20px;
  border-radius: var(--md-shape-lg);
  background: var(--md-surface-container-low);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  text-align: center;
  color: var(--md-on-surface-variant);
}
</style>
