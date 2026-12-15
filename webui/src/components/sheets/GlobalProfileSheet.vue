<template>
  <M3Sheet
    v-model="open"
    :title="t('global_sheet.title')"
    subtitle="Applies to all apps · Per-App overrides take priority"
    full-height
  >
    <div class="hx-group">
      <div class="hx-row">
        <div class="hx-row-icon" :class="enabled ? 'hx-row-icon--primary' : ''">
          <Globe :size="20" />
        </div>
        <div class="hx-row-body">
          <span class="hx-row-title">{{ t('global_sheet.enable_title') }}</span>
          <span class="hx-row-sub">{{ t('global_sheet.enable_sub') }}</span>
        </div>
        <M3Switch v-model="enabled" aria-label="Enable Global Spoofing" />
      </div>
    </div>

    <div class="safe-info-bar">
      <ShieldCheck :size="17" />
      <span>{{ t('home.global_protected_note') }}</span>
    </div>

    <!-- Global Device Identity -->
    <section class="sheet-block">
      <div class="hx-section-label">Global Device Identity</div>
      <div class="hx-card device-card">
        <div class="device-card-head">
          <div class="hx-row-icon hx-row-icon--primary">
            <Smartphone :size="20" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">
              {{ form.marketname || form.model || 'No global device selected' }}
            </span>
            <span class="hx-row-sub mono">
              {{
                form.brand || form.device
                  ? `${form.brand || '—'} · ${form.model || '—'} · ${form.device || '—'}`
                  : 'Pick from Saved, 16 Flagships, or 54,827 certified devices'
              }}
            </span>
          </div>
        </div>

        <div class="action-row">
          <button
            type="button"
            class="hx-btn hx-btn--filled hx-btn--sm"
            @click="devicePickerOpen = true"
          >
            <Search :size="16" />
            Choose Device
          </button>
          <button type="button" class="hx-btn hx-btn--tonal hx-btn--sm" @click="pickRandom">
            <Shuffle :size="16" />
            Random Flagship
          </button>
        </div>

        <div class="field-grid-2">
          <label class="hx-field">
            <span class="hx-field-label">Brand</span>
            <input v-model="form.brand" class="hx-input" placeholder="e.g. google" />
          </label>
          <label class="hx-field">
            <span class="hx-field-label">Model</span>
            <input v-model="form.model" class="hx-input mono" placeholder="e.g. Pixel 9 Pro XL" />
          </label>
        </div>
      </div>
    </section>

    <!-- Global Carrier, SIM & Region -->
    <section class="sheet-block">
      <div class="hx-section-label">Global Carrier, SIM & Region (Optional)</div>
      <div class="hx-card device-card">
        <div class="device-card-head">
          <div class="hx-row-icon" :class="carrierActive ? 'hx-row-icon--primary' : ''">
            <Radio :size="20" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">
              {{
                carrierActive
                  ? `${carrier.carrierName || 'Custom SIM'} (${carrier.country.toUpperCase() || '--'})`
                  : 'Using real SIM, carrier & timezone'
              }}
            </span>
            <span v-if="carrierActive" class="hx-row-sub mono">
              PLMN {{ carrier.plmn || '—' }} · {{ carrier.locale || '—' }} ·
              {{ carrier.timezone || '—' }}
            </span>
          </div>
        </div>
        <div class="action-row">
          <button
            type="button"
            class="hx-btn hx-btn--tonal hx-btn--sm"
            @click="carrierPickerOpen = true"
          >
            <Radio :size="16" />
            Select Region / Carrier
          </button>
          <button
            v-if="carrierActive"
            type="button"
            class="hx-btn hx-btn--outlined hx-btn--sm"
            @click="clearCarrier"
          >
            Clear
          </button>
        </div>
      </div>
    </section>

    <!-- Excluded Packages -->
    <section v-if="excludedList.length > 0" class="sheet-block">
      <div class="hx-section-label">Excluded from Global ({{ excludedList.length }})</div>
      <div class="hx-group">
        <div v-for="pkg in excludedList" :key="pkg" class="hx-row">
          <div class="hx-row-body">
            <span class="hx-row-title mono">{{ pkg }}</span>
            <span class="hx-row-sub">Bypasses Global profile</span>
          </div>
          <button
            type="button"
            class="hx-icon-btn"
            aria-label="Remove exclusion"
            @click="removeExcluded(pkg)"
          >
            <X :size="18" />
          </button>
        </div>
      </div>
    </section>

    <!-- Advanced Accordion -->
    <section class="sheet-block">
      <div class="hx-group">
        <button
          type="button"
          class="hx-row hx-row--clickable"
          @click="advancedOpen = !advancedOpen"
        >
          <div
            class="hx-row-icon"
            :class="safetyReport.findings.length > 0 ? 'hx-row-icon--warn' : ''"
          >
            <SlidersHorizontal :size="19" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">Advanced Global Properties</span>
            <span class="hx-row-sub">Fingerprint, Build ID, SoC, Custom Props</span>
          </div>
          <ChevronDown
            :size="18"
            class="hx-row-trail chevron-rot"
            :class="{ rotated: advancedOpen }"
          />
        </button>

        <div v-if="advancedOpen" class="advanced-body">
          <div class="field-grid-2">
            <label class="hx-field">
              <span class="hx-field-label">Manufacturer</span>
              <input v-model="form.manufacturer" class="hx-input" />
            </label>
            <label class="hx-field">
              <span class="hx-field-label">Market Name</span>
              <input v-model="form.marketname" class="hx-input" />
            </label>
            <label class="hx-field">
              <span class="hx-field-label">Device</span>
              <input v-model="form.device" class="hx-input mono" />
            </label>
            <label class="hx-field">
              <span class="hx-field-label">Product</span>
              <input v-model="form.product" class="hx-input mono" />
            </label>
            <label class="hx-field">
              <span class="hx-field-label">Build ID</span>
              <input v-model="form.build_id" class="hx-input mono" />
            </label>
            <label class="hx-field">
              <span class="hx-field-label">SoC Model</span>
              <input v-model="form.soc_model" class="hx-input mono" />
            </label>
          </div>
          <label class="hx-field">
            <span class="hx-field-label">Build Fingerprint</span>
            <input v-model="form.fingerprint" class="hx-input mono" />
          </label>
          <label class="hx-field">
            <span class="hx-field-label">Extra Custom Props (key=value)</span>
            <textarea v-model="extraPropsText" class="hx-textarea mono" />
          </label>
        </div>
      </div>
    </section>

    <template #footer>
      <button type="button" class="hx-btn hx-btn--outlined" @click="open = false">
        {{ t('common.cancel') }}
      </button>
      <button type="button" class="hx-btn hx-btn--filled" :disabled="saving" @click="handleSave">
        {{ saving ? t('common.loading') : t('common.save_apply') }}
      </button>
    </template>
  </M3Sheet>

  <DevicePickerSheet v-model="devicePickerOpen" @select="onDeviceSelected" />
  <CarrierPickerSheet v-model="carrierPickerOpen" @select="onCarrierSelected" />
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import {
  ChevronDown,
  Globe,
  Radio,
  Search,
  ShieldCheck,
  Shuffle,
  SlidersHorizontal,
  Smartphone,
  X,
} from '@lucide/vue'
import M3Sheet from '../m3/M3Sheet.vue'
import M3Switch from '../m3/M3Switch.vue'
import DevicePickerSheet from '../m3/DevicePickerSheet.vue'
import CarrierPickerSheet, { type CarrierSelection } from '../m3/CarrierPickerSheet.vue'
import { useConfigStore } from '../../stores/config'
import {
  extractCarrierState,
  extractNonCarrierPropsText,
  hasCarrierState,
  mergeCarrierAndRawProps,
  type CarrierState,
} from '../../utils/carrierProps'
import { pickRandomPreset, presetToTemplate } from '../../utils/offlinePresets'
import { evaluateDeviceSafety } from '../../utils/propSafety'
import { showToast } from '../../utils/toast'
import { useI18n } from '../../utils/i18n'
import type { DeviceInfo, GlobalConfig } from '../../types'

const props = defineProps<{ modelValue: boolean }>()
const emit = defineEmits<{ 'update:modelValue': [value: boolean] }>()

const { t } = useI18n()
const configStore = useConfigStore()

const open = computed({
  get: () => props.modelValue,
  set: (v: boolean) => emit('update:modelValue', v),
})

const enabled = ref(false)
const saving = ref(false)
const advancedOpen = ref(false)
const devicePickerOpen = ref(false)
const carrierPickerOpen = ref(false)
const excludedList = ref<string[]>([])
const extraPropsText = ref('')
const form = reactive<DeviceInfo>({})
const carrier = reactive<CarrierState>({
  carrierName: '',
  plmn: '',
  country: '',
  timezone: '',
  locale: '',
})

const carrierActive = computed(() => hasCarrierState(carrier))
const safetyReport = computed(() =>
  evaluateDeviceSafety({
    ...form,
    custom_props: mergeCarrierAndRawProps(carrier, extraPropsText.value),
  })
)

function loadState() {
  const g = configStore.globalConfig
  enabled.value = Boolean(g.enabled)
  excludedList.value = [...(g.exclude_packages || [])]
  for (const key of Object.keys(form) as (keyof DeviceInfo)[]) delete form[key]
  const { enabled: _e, template: _t, exclude_packages: _x, ...deviceFields } = g
  Object.assign(form, deviceFields)
  Object.assign(carrier, extractCarrierState(g.custom_props))
  extraPropsText.value = extractNonCarrierPropsText(g.custom_props)
  advancedOpen.value = false
}

watch(
  open,
  (isOpen) => {
    if (isOpen) loadState()
  },
  { immediate: true }
)

function onDeviceSelected(payload: { device: DeviceInfo }) {
  for (const key of Object.keys(form) as (keyof DeviceInfo)[]) delete form[key]
  Object.assign(form, payload.device)
  enabled.value = true
}

function pickRandom() {
  const preset = pickRandomPreset()
  onDeviceSelected({ device: presetToTemplate(preset) })
  showToast(`Loaded ${preset.displayName}`)
}

function onCarrierSelected(sel: CarrierSelection) {
  carrier.carrierName = sel.carrierName
  carrier.plmn = sel.plmn
  carrier.country = sel.country
  carrier.timezone = sel.timezone
  carrier.locale = sel.locale
}

function clearCarrier() {
  carrier.carrierName = ''
  carrier.plmn = ''
  carrier.country = ''
  carrier.timezone = ''
  carrier.locale = ''
}

function removeExcluded(pkg: string) {
  excludedList.value = excludedList.value.filter((p) => p !== pkg)
}

async function handleSave() {
  saving.value = true
  try {
    const next: GlobalConfig = {
      ...form,
      enabled: enabled.value,
      exclude_packages: excludedList.value,
      custom_props: mergeCarrierAndRawProps(carrier, extraPropsText.value),
    }
    await configStore.setGlobalConfig(next)
    showToast(
      enabled.value
        ? 'Global profile active. Restart apps to apply.'
        : 'Global spoofing turned off',
      'success'
    )
    open.value = false
  } catch (e) {
    showToast(e instanceof Error ? e.message : t('config.save_failed'), 'error')
  } finally {
    saving.value = false
  }
}
</script>

<style scoped>
.sheet-block {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.safe-info-bar {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 14px;
  border-radius: var(--r-md);
  background: var(--md-surface-container);
  color: var(--md-on-surface-variant);
  font-size: 13px;
}

.device-card {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.device-card-head {
  display: flex;
  align-items: center;
  gap: 12px;
}

.action-row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.field-grid-2 {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.chevron-rot {
  transition: transform 200ms var(--ease-emphasized);
}

.chevron-rot.rotated {
  transform: rotate(180deg);
}

.advanced-body {
  padding: 4px 16px 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  border-top: 1px solid var(--md-outline-variant);
}
</style>
