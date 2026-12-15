<template>
  <M3Sheet
    v-model="open"
    :title="editName ? 'Edit Profile' : 'New Profile'"
    subtitle="Reusable device profile for Global or Per-App"
    full-height
  >
    <div class="action-row">
      <button
        type="button"
        class="hx-btn hx-btn--tonal hx-btn--sm"
        @click="devicePickerOpen = true"
      >
        <Search :size="16" />
        Fill from 54k Catalog / Curated
      </button>
    </div>

    <label class="hx-field">
      <span class="hx-field-label">Profile Key Name</span>
      <input
        v-model="profileName"
        class="hx-input mono"
        placeholder="e.g. rog_phone_9_pro"
        :disabled="Boolean(editName)"
      />
    </label>

    <div class="field-grid-2">
      <label class="hx-field">
        <span class="hx-field-label">Brand</span>
        <input v-model="form.brand" class="hx-input" placeholder="e.g. asus" />
      </label>
      <label class="hx-field">
        <span class="hx-field-label">Manufacturer</span>
        <input v-model="form.manufacturer" class="hx-input" placeholder="e.g. asus" />
      </label>
      <label class="hx-field">
        <span class="hx-field-label">Market Name</span>
        <input v-model="form.marketname" class="hx-input" placeholder="ROG Phone 9 Pro" />
      </label>
      <label class="hx-field">
        <span class="hx-field-label">Model</span>
        <input v-model="form.model" class="hx-input mono" placeholder="ASUS_AI2501" />
      </label>
      <label class="hx-field">
        <span class="hx-field-label">Device Codename</span>
        <input v-model="form.device" class="hx-input mono" placeholder="AI2501" />
      </label>
      <label class="hx-field">
        <span class="hx-field-label">Product</span>
        <input v-model="form.product" class="hx-input mono" placeholder="WW_AI2501" />
      </label>
      <label class="hx-field">
        <span class="hx-field-label">Build ID</span>
        <input v-model="form.build_id" class="hx-input mono" placeholder="AQ3A.240812.002" />
      </label>
      <label class="hx-field">
        <span class="hx-field-label">SoC Model</span>
        <input v-model="form.soc_model" class="hx-input mono" placeholder="SM8750" />
      </label>
    </div>

    <label class="hx-field">
      <span class="hx-field-label">Build Fingerprint</span>
      <input
        v-model="form.fingerprint"
        class="hx-input mono"
        placeholder="brand/product/device:15/..."
      />
    </label>

    <div class="hx-card carrier-inline">
      <div class="hx-row-body">
        <span class="hx-row-title">
          {{
            carrierActive
              ? `${carrier.carrierName} (${carrier.country.toUpperCase()})`
              : 'Optional SIM / Region Preset'
          }}
        </span>
        <span class="hx-row-sub mono">
          {{ carrierActive ? `${carrier.locale} · ${carrier.timezone}` : 'Not set' }}
        </span>
      </div>
      <div class="action-row">
        <button
          type="button"
          class="hx-btn hx-btn--tonal hx-btn--sm"
          @click="carrierPickerOpen = true"
        >
          Pick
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

    <template #footer>
      <button type="button" class="hx-btn hx-btn--outlined" @click="open = false">Cancel</button>
      <button type="button" class="hx-btn hx-btn--filled" :disabled="saving" @click="handleSave">
        {{ saving ? 'Saving...' : 'Save Profile' }}
      </button>
    </template>
  </M3Sheet>

  <DevicePickerSheet v-model="devicePickerOpen" initial-tab="curated" @select="onDevicePicked" />
  <CarrierPickerSheet v-model="carrierPickerOpen" @select="onCarrierPicked" />
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import { Search } from '@lucide/vue'
import M3Sheet from '../m3/M3Sheet.vue'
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
import { showToast } from '../../utils/toast'
import type { DeviceInfo, Template } from '../../types'

const props = defineProps<{
  modelValue: boolean
  editName?: string | null
  initialTemplate?: Template | null
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
}>()

const configStore = useConfigStore()

const open = computed({
  get: () => props.modelValue,
  set: (v: boolean) => emit('update:modelValue', v),
})

const profileName = ref('')
const saving = ref(false)
const devicePickerOpen = ref(false)
const carrierPickerOpen = ref(false)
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

function hydrate(name: string, tpl?: Template | null) {
  profileName.value = name
  for (const key of Object.keys(form) as (keyof DeviceInfo)[]) delete form[key]
  clearCarrier()
  extraPropsText.value = ''
  if (tpl) {
    Object.assign(form, tpl)
    Object.assign(carrier, extractCarrierState(tpl.custom_props))
    extraPropsText.value = extractNonCarrierPropsText(tpl.custom_props)
  }
}

watch(
  () => [open.value, props.editName, props.initialTemplate],
  ([isOpen]) => {
    if (!isOpen) return
    if (props.editName) {
      hydrate(props.editName, props.initialTemplate || configStore.getTemplate(props.editName))
    } else {
      hydrate('', props.initialTemplate || null)
    }
  },
  { immediate: true }
)

function onDevicePicked(payload: { device: DeviceInfo; label: string }) {
  for (const key of Object.keys(form) as (keyof DeviceInfo)[]) delete form[key]
  Object.assign(form, payload.device)
  if (!props.editName && !profileName.value.trim()) {
    profileName.value = payload.label
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, '_')
      .replace(/^_|_$/g, '')
  }
}

function onCarrierPicked(sel: CarrierSelection) {
  Object.assign(carrier, sel)
}

function clearCarrier() {
  carrier.carrierName = ''
  carrier.plmn = ''
  carrier.country = ''
  carrier.timezone = ''
  carrier.locale = ''
}

async function handleSave() {
  const cleanName = profileName.value.trim().replace(/\s+/g, '_')
  if (!cleanName) {
    showToast('Please enter a profile name', 'error')
    return
  }
  saving.value = true
  try {
    const payload: Template = {
      ...form,
      custom_props: mergeCarrierAndRawProps(carrier, extraPropsText.value),
    }
    await configStore.setTemplate(cleanName, payload)
    showToast(`Profile "${cleanName}" saved`, 'success')
    open.value = false
  } finally {
    saving.value = false
  }
}
</script>

<style scoped>
.action-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.field-grid-2 {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.carrier-inline {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 14px 16px;
}
</style>
