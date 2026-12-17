<template>
  <M3Sheet
    :model-value="modelValue"
    :title="templateName ? `Edit ${templateName}` : 'New Persona'"
    subtitle="Edit device properties, DPI, Widevine DRM & carrier flags"
    full-height
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <article class="pe-card">
      <div class="pe-field">
        <label class="t-label-md pe-label">Persona / Template Name</label>
        <input v-model="nameInput" type="text" class="st-input" placeholder="Pixel 9 Pro XL" />
      </div>
      <div class="pe-grid">
        <div class="pe-field">
          <label class="t-label-md pe-label">Brand</label>
          <input v-model="form.brand" type="text" class="st-input" placeholder="google" />
        </div>
        <div class="pe-field">
          <label class="t-label-md pe-label">Model</label>
          <input v-model="form.model" type="text" class="st-input" placeholder="Pixel 9 Pro XL" />
        </div>
        <div class="pe-field">
          <label class="t-label-md pe-label">Device / Codename</label>
          <input v-model="form.device" type="text" class="st-input" placeholder="komodo" />
        </div>
        <div class="pe-field">
          <label class="t-label-md pe-label">Manufacturer</label>
          <input v-model="form.manufacturer" type="text" class="st-input" placeholder="Google" />
        </div>
        <div class="pe-field">
          <label class="t-label-md pe-label">Android Version</label>
          <input v-model="form.android_version" type="text" class="st-input" placeholder="15" />
        </div>
        <div class="pe-field">
          <label class="t-label-md pe-label">Density (DPI)</label>
          <input v-model="dpiInput" type="number" class="st-input tabular" placeholder="480" />
        </div>
        <div class="pe-field">
          <label class="t-label-md pe-label">Security Patch</label>
          <input
            v-model="form.security_patch"
            type="text"
            class="st-input"
            placeholder="2025-11-05"
          />
        </div>
        <div class="pe-field">
          <label class="t-label-md pe-label">SoC Model</label>
          <input v-model="form.soc_model" type="text" class="st-input" placeholder="Tensor G4" />
        </div>
        <div class="pe-field">
          <label class="t-label-md pe-label">SoC Platform</label>
          <input v-model="form.soc_platform" type="text" class="st-input" placeholder="zumapro" />
        </div>
        <div class="pe-field">
          <label class="t-label-md pe-label">Serial</label>
          <input
            v-model="form.serial"
            type="text"
            class="st-input t-mono-sm"
            placeholder="Optional"
          />
        </div>
        <div class="pe-field">
          <label class="t-label-md pe-label">First API Level</label>
          <input v-model="firstApiInput" type="number" class="st-input tabular" placeholder="35" />
        </div>
      </div>
      <div class="pe-field">
        <label class="t-label-md pe-label">Build Fingerprint</label>
        <textarea v-model="form.fingerprint" rows="2" class="st-textarea" />
      </div>
      <div class="pe-field">
        <label class="t-label-md pe-label">Vendor Fingerprint</label>
        <textarea
          v-model="form.vendor_fingerprint"
          rows="2"
          class="st-textarea"
          placeholder="Optional ro.vendor.build.fingerprint"
        />
      </div>
    </article>

    <!-- Widevine DRM Level -->
    <article class="pe-card">
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-md pe-title">Widevine DRM Level</span>
          <span class="t-body-sm pe-sub">Override MediaDrm security level (L1 or L3)</span>
        </div>
      </div>
      <M3Segmented
        v-model="drmLevel"
        :options="[
          { value: '', label: 'Off' },
          { value: 'L1', label: 'Widevine L1' },
          { value: 'L3', label: 'Widevine L3' },
        ]"
      />
    </article>

    <!-- Carrier & Region -->
    <article class="pe-card">
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-md pe-title">Carrier &amp; Region</span>
          <span class="t-body-sm pe-sub">
            {{
              hasCarrier
                ? `${carrier.carrierName} • ${carrier.country.toUpperCase()} • ${carrier.timezone}`
                : 'Optional carrier/SIM/timezone spoofing'
            }}
          </span>
        </div>
        <div class="pe-actions">
          <button
            v-if="hasCarrier"
            type="button"
            class="st-pill-btn st-pill-btn--error-text"
            @click="clearCarrier"
          >
            Clear
          </button>
          <button
            type="button"
            class="st-pill-btn st-pill-btn--secondary"
            @click="carrierPickerOpen = true"
          >
            {{ hasCarrier ? 'Change' : 'Select' }}
          </button>
        </div>
      </div>
    </article>

    <!-- Region & Pure-Zygisk Binder Shields -->
    <article class="pe-card">
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-md pe-title">Region &amp; Pure-Zygisk Shields</span>
          <span class="t-body-sm pe-sub"
            >Locale/TimeZone + Binder VPN/ADB/Installer shields (no LSPosed)</span
          >
        </div>
      </div>
      <div class="pe-grid">
        <div class="pe-field">
          <label class="t-label-md pe-label">Locale Tag</label>
          <input v-model="form.locale" type="text" class="st-input" placeholder="en-US" />
        </div>
        <div class="pe-field">
          <label class="t-label-md pe-label">Timezone ID</label>
          <input
            v-model="form.timezone"
            type="text"
            class="st-input"
            placeholder="America/New_York"
          />
        </div>
      </div>
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-sm pe-title">Hide VPN Transport</span>
          <span class="t-body-sm pe-sub">Strip TRANSPORT_VPN from ConnectivityManager</span>
        </div>
        <M3Switch v-model="form.hide_vpn" size="md" />
      </div>
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-sm pe-title">Hide ADB &amp; Dev Mode</span>
          <span class="t-body-sm pe-sub">Return 0 for adb_enabled &amp; development_settings</span>
        </div>
        <M3Switch v-model="form.hide_adb" size="md" />
      </div>
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-sm pe-title">Spoof Play Store Installer</span>
          <span class="t-body-sm pe-sub">Report com.android.vending to apps</span>
        </div>
        <M3Switch v-model="spoofInstallerPlay" size="md" />
      </div>
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-sm pe-title">Full Browser &amp; WebView Shield</span>
          <span class="t-body-sm pe-sub">Spoof WebGL/Vulkan GPU, uname(), /proc &amp; HTTP UA</span>
        </div>
        <M3Switch v-model="form.browser_spoof" size="md" />
      </div>
      <div v-if="form.browser_spoof" class="pe-grid">
        <div class="pe-field">
          <label class="t-label-md pe-label">GPU Vendor</label>
          <input
            v-model="form.gpu_vendor"
            type="text"
            class="st-input"
            placeholder="Auto (SoC-matched)"
          />
        </div>
        <div class="pe-field">
          <label class="t-label-md pe-label">GPU Renderer</label>
          <input
            v-model="form.gpu_renderer"
            type="text"
            class="st-input"
            placeholder="Auto (Adreno / Mali)"
          />
        </div>
      </div>
      <div class="pe-field">
        <label class="t-label-md pe-label">Live Android ID (No-Reboot)</label>
        <input
          v-model="form.android_id"
          type="text"
          maxlength="16"
          class="st-input t-mono-md"
          placeholder="Optional 16-hex instant SSAID"
        />
      </div>
    </article>

    <!-- Extra Custom Props -->
    <article class="pe-card">
      <div class="pe-field">
        <label class="t-label-md pe-label">Custom Props (key=value per line)</label>
        <textarea v-model="rawProps" rows="3" class="st-textarea" />
      </div>
    </article>

    <template #footer>
      <button
        v-if="templateName"
        type="button"
        class="st-pill-btn st-pill-btn--error-text st-pill-btn--lg"
        :disabled="saving"
        @click="onDelete"
      >
        Delete
      </button>
      <button
        type="button"
        class="st-pill-btn st-pill-btn--primary st-pill-btn--lg pe-save"
        :disabled="saving"
        @click="onSave"
      >
        {{ saving ? 'Saving...' : 'Save Profile' }}
      </button>
    </template>

    <CarrierPickerSheet v-model="carrierPickerOpen" @select="onPickCarrier" />
  </M3Sheet>
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import M3Sheet from '../m3/M3Sheet.vue'
import M3Segmented from '../m3/M3Segmented.vue'
import M3Switch from '../m3/M3Switch.vue'
import CarrierPickerSheet from '../m3/CarrierPickerSheet.vue'
import { useConfigStore } from '../../stores/config'
import type { Template } from '../../types'
import {
  extractCarrierState,
  extractNonCarrierPropsText,
  hasCarrierState,
  mergeCarrierAndRawProps,
  type CarrierState,
} from '../../utils/carrierProps'
import { showToast } from '../../utils/toast'

const props = defineProps<{
  modelValue: boolean
  templateName: string
  templateData: Template | null
}>()

const emit = defineEmits<{ 'update:modelValue': [value: boolean] }>()

const configStore = useConfigStore()

const nameInput = ref('')
const dpiInput = ref('')
const firstApiInput = ref('')
const drmLevel = ref('')
const rawProps = ref('')
const saving = ref(false)
const carrierPickerOpen = ref(false)

const form = reactive({
  brand: '',
  manufacturer: '',
  model: '',
  device: '',
  product: '',
  fingerprint: '',
  vendor_fingerprint: '',
  android_version: '',
  security_patch: '',
  soc_model: '',
  soc_platform: '',
  serial: '',
  locale: '',
  timezone: '',
  hide_vpn: false,
  hide_adb: false,
  browser_spoof: false,
  gpu_vendor: '',
  gpu_renderer: '',
  android_id: '',
})
const spoofInstallerPlay = ref(false)

const carrier = reactive<CarrierState>({
  carrierName: '',
  plmn: '',
  country: '',
  timezone: '',
  locale: '',
})

const hasCarrier = computed(() => hasCarrierState(carrier))

watch(
  () => props.modelValue,
  (open) => {
    if (!open) return
    nameInput.value = props.templateName || ''
    const t = props.templateData
    form.brand = t?.brand || ''
    form.manufacturer = t?.manufacturer || ''
    form.model = t?.model || ''
    form.device = t?.device || ''
    form.product = t?.product || ''
    form.fingerprint = t?.fingerprint || ''
    form.vendor_fingerprint = t?.vendor_fingerprint || ''
    form.android_version = t?.android_version || ''
    form.security_patch = t?.security_patch || ''
    form.soc_model = t?.soc_model || ''
    form.soc_platform = t?.soc_platform || ''
    form.serial = t?.serial || ''
    dpiInput.value = t?.dpi ? String(t.dpi) : ''
    firstApiInput.value = t?.first_api_level ? String(t.first_api_level) : ''
    drmLevel.value = t?.drm_security_level ? String(t.drm_security_level) : ''

    const c = extractCarrierState(t?.custom_props)
    carrier.carrierName = c.carrierName
    carrier.plmn = c.plmn
    carrier.country = c.country
    carrier.timezone = c.timezone
    carrier.locale = c.locale
    form.locale = t?.locale || c.locale || ''
    form.timezone = t?.timezone || c.timezone || ''
    form.hide_vpn = Boolean(t?.hide_vpn)
    form.hide_adb = Boolean(t?.hide_adb)
    form.browser_spoof = Boolean(t?.browser_spoof)
    form.gpu_vendor = t?.gpu_vendor || ''
    form.gpu_renderer = t?.gpu_renderer || ''
    form.android_id = t?.android_id || ''
    spoofInstallerPlay.value = t?.spoof_installer === 'com.android.vending'
    rawProps.value = extractNonCarrierPropsText(t?.custom_props)
  }
)

function onPickCarrier(next: CarrierState) {
  carrier.carrierName = next.carrierName
  carrier.plmn = next.plmn
  carrier.country = next.country
  carrier.timezone = next.timezone
  carrier.locale = next.locale
  if (next.locale) form.locale = next.locale
  if (next.timezone) form.timezone = next.timezone
}

function clearCarrier() {
  carrier.carrierName = ''
  carrier.plmn = ''
  carrier.country = ''
  carrier.timezone = ''
  carrier.locale = ''
  form.locale = ''
  form.timezone = ''
}

async function onSave() {
  const cleanName = nameInput.value.trim()
  if (!cleanName) {
    showToast('Profile name is required', 'error')
    return
  }
  saving.value = true
  try {
    const dpiNum = parseInt(String(dpiInput.value || '').trim(), 10)
    const firstApiNum = parseInt(String(firstApiInput.value || '').trim(), 10)
    if (form.locale.trim()) carrier.locale = form.locale.trim()
    if (form.timezone.trim()) carrier.timezone = form.timezone.trim()
    const customProps = mergeCarrierAndRawProps(carrier, rawProps.value)
    const next: Template = {
      ...(props.templateData || {}),
      brand: form.brand.trim() || undefined,
      manufacturer: form.manufacturer.trim() || undefined,
      model: form.model.trim() || undefined,
      device: form.device.trim() || undefined,
      product: form.product.trim() || undefined,
      fingerprint: form.fingerprint.trim() || undefined,
      vendor_fingerprint: form.vendor_fingerprint.trim() || undefined,
      android_version: form.android_version.trim() || undefined,
      security_patch: form.security_patch.trim() || undefined,
      soc_model: form.soc_model.trim() || undefined,
      soc_platform: form.soc_platform.trim() || undefined,
      serial: form.serial.trim() || undefined,
      locale: form.locale.trim() || undefined,
      timezone: form.timezone.trim() || undefined,
      hide_vpn: form.hide_vpn || undefined,
      hide_adb: form.hide_adb || undefined,
      browser_spoof: form.browser_spoof || undefined,
      gpu_vendor: form.gpu_vendor.trim() || undefined,
      gpu_renderer: form.gpu_renderer.trim() || undefined,
      android_id: form.android_id.trim().toLowerCase() || undefined,
      spoof_installer: spoofInstallerPlay.value ? 'com.android.vending' : undefined,
      first_api_level: !Number.isNaN(firstApiNum) && firstApiNum > 0 ? firstApiNum : undefined,
      drm_security_level: drmLevel.value ? (drmLevel.value as 'L1' | 'L3') : undefined,
      dpi: !Number.isNaN(dpiNum) && dpiNum > 0 ? dpiNum : undefined,
      custom_props: customProps,
    }
    if (props.templateName && props.templateName !== cleanName) {
      await configStore.deleteTemplate(props.templateName)
    }
    await configStore.setTemplate(cleanName, next)
    showToast(`Saved "${cleanName}"`, 'success')
    emit('update:modelValue', false)
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to save persona', 'error')
  } finally {
    saving.value = false
  }
}

async function onDelete() {
  if (!props.templateName) return
  saving.value = true
  try {
    await configStore.deleteTemplate(props.templateName)
    showToast(`Deleted "${props.templateName}"`)
    emit('update:modelValue', false)
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to delete persona', 'error')
  } finally {
    saving.value = false
  }
}
</script>

<style scoped>
.pe-card {
  border-radius: 16px;
  background: var(--md-surface-container-low);
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.pe-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.pe-field {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.pe-label {
  color: var(--md-on-surface-variant);
}

.pe-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.pe-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  flex: 1;
}

.pe-title {
  color: var(--md-on-surface);
}

.pe-sub {
  color: var(--md-on-surface-variant);
}

.pe-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.pe-save {
  flex: 1;
}
</style>
