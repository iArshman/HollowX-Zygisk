<template>
  <M3Sheet
    :model-value="modelValue"
    :title="templateName ? `Edit ${templateName}` : 'New Profile'"
    subtitle="Customize phone details, privacy shields &amp; region"
    full-height
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <!-- Core Profile Name & Basics -->
    <article class="pe-card">
      <div class="pe-field">
        <label class="t-label-md pe-label">Profile Name</label>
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
      </div>
    </article>

    <!-- Privacy Shields -->
    <article class="pe-card">
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-md pe-title">Privacy Shields</span>
          <span class="t-body-sm pe-sub">Default protections whenever this profile is active</span>
        </div>
      </div>
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-sm pe-title">Hide VPN</span>
          <span class="t-body-sm pe-sub">Stops apps from detecting active VPN connections</span>
        </div>
        <M3Switch v-model="form.hide_vpn" size="md" aria-label="Hide VPN" />
      </div>
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-sm pe-title">Hide Developer Mode</span>
          <span class="t-body-sm pe-sub">Hides USB debugging and developer options</span>
        </div>
        <M3Switch v-model="form.hide_adb" size="md" aria-label="Hide Developer Mode" />
      </div>
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-sm pe-title">Browser &amp; Web Privacy</span>
          <span class="t-body-sm pe-sub">
            Protects browsers and web views from hardware fingerprinting
          </span>
        </div>
        <M3Switch v-model="form.browser_spoof" size="md" aria-label="Browser and Web Privacy" />
      </div>
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-sm pe-title">Pretend Installed from Play Store</span>
          <span class="t-body-sm pe-sub"
            >Makes sideloaded apps appear installed from Google Play</span
          >
        </div>
        <M3Switch
          v-model="spoofInstallerPlay"
          size="md"
          aria-label="Pretend installed from Play Store"
        />
      </div>
      <div class="pe-field">
        <span class="t-label-md pe-label">Streaming Quality (Widevine)</span>
        <M3Segmented
          v-model="drmLevel"
          :options="[
            { value: '', label: 'Default' },
            { value: 'L1', label: 'HD (L1)' },
            { value: 'L3', label: 'Standard (L3)' },
          ]"
        />
      </div>
    </article>

    <!-- Carrier, Region & Quick Location -->
    <article class="pe-card">
      <div class="pe-row">
        <div class="pe-copy">
          <span class="t-title-md pe-title">Region, Carrier &amp; Location</span>
          <span class="t-body-sm pe-sub">
            {{
              hasCarrier
                ? `${carrier.carrierName} • ${carrier.country.toUpperCase()} • ${carrier.timezone}`
                : 'Optional: match a mobile carrier, region, or city location'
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

      <div class="pe-field">
        <span class="t-label-md pe-label">Quick Location</span>
        <div class="pe-chips">
          <button type="button" class="pe-chip t-label-md" @click="setCoords(40.7128, -74.006)">
            New York
          </button>
          <button type="button" class="pe-chip t-label-md" @click="setCoords(51.5074, -0.1278)">
            London
          </button>
          <button type="button" class="pe-chip t-label-md" @click="setCoords(35.6762, 139.6503)">
            Tokyo
          </button>
          <button type="button" class="pe-chip t-label-md" @click="setCoords(1.3521, 103.8198)">
            Singapore
          </button>
          <button
            v-if="latInput || lonInput"
            type="button"
            class="pe-chip t-label-md"
            @click="clearCoords"
          >
            Clear Location
          </button>
        </div>
        <p v-if="latInput && lonInput" class="t-body-sm pe-sub">
          Custom location active ({{ Number(latInput).toFixed(2) }},
          {{ Number(lonInput).toFixed(2) }})
        </p>
      </div>
    </article>

    <!-- Collapsed Advanced Details -->
    <article class="pe-card">
      <button
        type="button"
        class="pe-adv-toggle"
        :aria-expanded="showAdvanced"
        @click="showAdvanced = !showAdvanced"
      >
        <div class="pe-copy">
          <span class="t-title-sm pe-title">Advanced Details</span>
          <span class="t-body-sm pe-sub">
            Fine-tune build details, hardware specs, graphics, and custom properties
          </span>
        </div>
        <span
          class="material-symbols-outlined pe-chev"
          :class="{ 'is-open': showAdvanced }"
          style="font-size: 20px"
          aria-hidden="true"
        >
          expand_more
        </span>
      </button>

      <Transition name="m3-expand">
        <div v-if="showAdvanced" class="pe-adv-panel">
          <div class="pe-grid">
            <div class="pe-field">
              <label class="t-label-md pe-label">Device Codename</label>
              <input v-model="form.device" type="text" class="st-input" placeholder="komodo" />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">Manufacturer</label>
              <input
                v-model="form.manufacturer"
                type="text"
                class="st-input"
                placeholder="Google"
              />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">Android Version</label>
              <input v-model="form.android_version" type="text" class="st-input" placeholder="15" />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">Screen Density (DPI)</label>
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
              <label class="t-label-md pe-label">Processor Model</label>
              <input
                v-model="form.soc_model"
                type="text"
                class="st-input"
                placeholder="Tensor G4"
              />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">Chipset Platform</label>
              <input
                v-model="form.soc_platform"
                type="text"
                class="st-input"
                placeholder="zumapro"
              />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">First API Level</label>
              <input
                v-model="firstApiInput"
                type="number"
                class="st-input tabular"
                placeholder="35"
              />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">Language Tag</label>
              <input v-model="form.locale" type="text" class="st-input" placeholder="en-US" />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">Timezone</label>
              <input
                v-model="form.timezone"
                type="text"
                class="st-input"
                placeholder="America/New_York"
              />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">RAM (GB)</label>
              <input v-model="ramGbInput" type="number" class="st-input tabular" placeholder="16" />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">Storage (GB)</label>
              <input
                v-model="storageGbInput"
                type="number"
                class="st-input tabular"
                placeholder="512"
              />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">Battery (mAh)</label>
              <input
                v-model="batteryMahInput"
                type="number"
                class="st-input tabular"
                placeholder="5000"
              />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">Uptime (secs)</label>
              <input
                v-model="uptimeInput"
                type="number"
                class="st-input tabular"
                placeholder="Auto"
              />
            </div>
          </div>

          <div class="pe-field">
            <label class="t-label-md pe-label">Serial Number</label>
            <div class="pe-inline">
              <input
                v-model="form.serial"
                type="text"
                class="st-input t-mono-sm"
                placeholder="Optional serial"
              />
              <button
                type="button"
                class="st-pill-btn st-pill-btn--secondary pe-gen-btn"
                @click="form.serial = generateRandomSerial()"
              >
                New
              </button>
            </div>
          </div>

          <div class="pe-field">
            <label class="t-label-md pe-label">Device ID</label>
            <div class="pe-inline">
              <input
                v-model="form.android_id"
                type="text"
                maxlength="32"
                class="st-input t-mono-md"
                placeholder="16-character ID"
              />
              <button
                type="button"
                class="st-pill-btn st-pill-btn--secondary pe-gen-btn"
                @click="form.android_id = generateRandomSsaid()"
              >
                New
              </button>
            </div>
          </div>

          <div class="pe-field">
            <label class="t-label-md pe-label">Wi-Fi Address</label>
            <div class="pe-inline">
              <input
                v-model="form.wifi_mac"
                type="text"
                class="st-input t-mono-sm"
                placeholder="02:xx:xx:xx:xx:xx"
              />
              <button
                type="button"
                class="st-pill-btn st-pill-btn--secondary pe-gen-btn"
                @click="form.wifi_mac = generateRandomWifiMac()"
              >
                New
              </button>
            </div>
          </div>

          <div class="pe-field">
            <label class="t-label-md pe-label">Boot ID</label>
            <div class="pe-inline">
              <input
                v-model="form.boot_id"
                type="text"
                class="st-input t-mono-sm"
                placeholder="Optional random UUID"
              />
              <button
                type="button"
                class="st-pill-btn st-pill-btn--secondary pe-gen-btn"
                @click="form.boot_id = generateRandomBootId()"
              >
                New
              </button>
            </div>
          </div>

          <div class="pe-field">
            <label class="t-label-md pe-label">System Fingerprint</label>
            <textarea v-model="form.fingerprint" rows="2" class="st-textarea" />
          </div>
          <div class="pe-field">
            <label class="t-label-md pe-label">Vendor Fingerprint</label>
            <textarea
              v-model="form.vendor_fingerprint"
              rows="2"
              class="st-textarea"
              placeholder="Optional vendor fingerprint"
            />
          </div>

          <div v-if="form.browser_spoof" class="pe-grid">
            <div class="pe-field">
              <label class="t-label-md pe-label">Graphics Vendor</label>
              <input
                v-model="form.gpu_vendor"
                type="text"
                class="st-input"
                placeholder="Auto (matched to phone)"
              />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">Graphics Renderer</label>
              <input
                v-model="form.gpu_renderer"
                type="text"
                class="st-input"
                placeholder="Auto (Adreno / Mali)"
              />
            </div>
          </div>
          <div class="pe-field">
            <label class="t-label-md pe-label">OpenGL Version</label>
            <input
              v-model="form.gl_version"
              type="text"
              class="st-input t-mono-sm"
              placeholder="OpenGL ES 3.2"
            />
          </div>
          <div class="pe-grid">
            <div class="pe-field">
              <label class="t-label-md pe-label">Vulkan Vendor ID</label>
              <input
                v-model="form.vulkan_vendor_id"
                type="text"
                class="st-input t-mono-sm"
                placeholder="0x5143"
              />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">Vulkan Device ID</label>
              <input
                v-model="form.vulkan_device_id"
                type="text"
                class="st-input t-mono-sm"
                placeholder="0x43051000"
              />
            </div>
          </div>
          <div class="pe-grid">
            <div class="pe-field">
              <label class="t-label-md pe-label">Location Latitude</label>
              <input
                v-model="latInput"
                type="number"
                step="any"
                class="st-input tabular"
                placeholder="40.7128"
              />
            </div>
            <div class="pe-field">
              <label class="t-label-md pe-label">Location Longitude</label>
              <input
                v-model="lonInput"
                type="number"
                step="any"
                class="st-input tabular"
                placeholder="-74.0060"
              />
            </div>
          </div>

          <button
            v-if="hasAnyRandomTokens"
            type="button"
            class="st-pill-btn st-pill-btn--secondary"
            @click="freezeAllTokens"
          >
            Lock Random IDs
          </button>

          <div class="pe-field">
            <label class="t-label-md pe-label">Custom Properties (key=value per line)</label>
            <textarea v-model="rawProps" rows="3" class="st-textarea" />
          </div>
        </div>
      </Transition>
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
import {
  freezeGeneratorTokens,
  generateRandomBootId,
  generateRandomSerial,
  generateRandomSsaid,
  generateRandomWifiMac,
  hasGeneratorTokens,
} from '../../utils/offlinePresets'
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
const ramGbInput = ref('')
const storageGbInput = ref('')
const batteryMahInput = ref('')
const uptimeInput = ref('')
const latInput = ref('')
const lonInput = ref('')
const drmLevel = ref('')
const rawProps = ref('')
const saving = ref(false)
const showAdvanced = ref(false)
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
  gl_version: '',
  vulkan_vendor_id: '',
  vulkan_device_id: '',
  boot_id: '',
  wifi_mac: '',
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
    form.gl_version = t?.gl_version || ''
    form.vulkan_vendor_id = t?.vulkan_vendor_id || ''
    form.vulkan_device_id = t?.vulkan_device_id || ''
    form.boot_id = t?.boot_id || ''
    form.wifi_mac = t?.wifi_mac || ''
    form.android_id = t?.android_id || ''
    ramGbInput.value = t?.ram_gb ? String(t.ram_gb) : ''
    storageGbInput.value = t?.storage_gb ? String(t.storage_gb) : ''
    batteryMahInput.value = t?.battery_mah ? String(t.battery_mah) : ''
    uptimeInput.value = t?.uptime_secs !== undefined ? String(t.uptime_secs) : ''
    latInput.value = t?.location_lat !== undefined ? String(t.location_lat) : ''
    lonInput.value = t?.location_lon !== undefined ? String(t.location_lon) : ''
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

const hasAnyRandomTokens = computed(() =>
  [form.serial, form.android_id, form.boot_id, form.wifi_mac, rawProps.value].some((v) =>
    hasGeneratorTokens(v)
  )
)

function setCoords(lat: number, lon: number) {
  latInput.value = String(lat)
  lonInput.value = String(lon)
}

function clearCoords() {
  latInput.value = ''
  lonInput.value = ''
}

function freezeAllTokens() {
  if (form.serial) form.serial = freezeGeneratorTokens(form.serial)
  if (form.android_id) form.android_id = freezeGeneratorTokens(form.android_id)
  if (form.boot_id) form.boot_id = freezeGeneratorTokens(form.boot_id)
  if (form.wifi_mac) form.wifi_mac = freezeGeneratorTokens(form.wifi_mac)
  if (rawProps.value) rawProps.value = freezeGeneratorTokens(rawProps.value)
  showToast('Random IDs locked into fixed values', 'success')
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
    const ramNum = parseInt(String(ramGbInput.value || '').trim(), 10)
    const storageNum = parseInt(String(storageGbInput.value || '').trim(), 10)
    const batteryNum = parseInt(String(batteryMahInput.value || '').trim(), 10)
    const uptimeNum = parseInt(String(uptimeInput.value || '').trim(), 10)
    const latNum = parseFloat(String(latInput.value || '').trim())
    const lonNum = parseFloat(String(lonInput.value || '').trim())
    carrier.locale = form.locale.trim()
    carrier.timezone = form.timezone.trim()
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
      gl_version: form.gl_version.trim() || undefined,
      vulkan_vendor_id: form.vulkan_vendor_id.trim() || undefined,
      vulkan_device_id: form.vulkan_device_id.trim() || undefined,
      boot_id: form.boot_id.trim() || undefined,
      wifi_mac: form.wifi_mac.trim() || undefined,
      android_id: form.android_id.trim() || undefined,
      ram_gb: !Number.isNaN(ramNum) && ramNum > 0 ? ramNum : undefined,
      storage_gb: !Number.isNaN(storageNum) && storageNum > 0 ? storageNum : undefined,
      battery_mah: !Number.isNaN(batteryNum) && batteryNum >= 500 ? batteryNum : undefined,
      uptime_secs: !Number.isNaN(uptimeNum) && uptimeNum >= 0 ? uptimeNum : undefined,
      location_lat: Number.isFinite(latNum) && latNum >= -90 && latNum <= 90 ? latNum : undefined,
      location_lon: Number.isFinite(lonNum) && lonNum >= -180 && lonNum <= 180 ? lonNum : undefined,
      spoof_installer: spoofInstallerPlay.value ? 'com.android.vending' : undefined,
      first_api_level: !Number.isNaN(firstApiNum) && firstApiNum > 0 ? firstApiNum : undefined,
      drm_security_level: drmLevel.value ? (drmLevel.value as 'L1' | 'L3') : undefined,
      dpi: !Number.isNaN(dpiNum) && dpiNum > 0 ? dpiNum : undefined,
      custom_props: customProps,
    }
    if (props.templateName && props.templateName !== cleanName) {
      await configStore.renameTemplate(props.templateName, cleanName, next)
    } else {
      await configStore.setTemplate(cleanName, next)
    }
    showToast(`Saved "${cleanName}"`, 'success')
    emit('update:modelValue', false)
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to save phone profile', 'error')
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
    showToast(err instanceof Error ? err.message : 'Failed to delete phone profile', 'error')
  } finally {
    saving.value = false
  }
}
</script>

<style scoped>
.pe-card {
  border-radius: var(--md-shape-lg);
  background: var(--md-surface-container-low);
  border: 1px solid var(--md-outline-subtle);
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.pe-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.pe-field {
  display: flex;
  flex-direction: column;
  gap: 5px;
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

.pe-inline {
  display: flex;
  align-items: center;
  gap: 6px;
}

.pe-inline .st-input {
  flex: 1;
  min-width: 0;
}

.pe-gen-btn {
  padding: 8px 12px;
  flex-shrink: 0;
}

.pe-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.pe-chip {
  min-height: 32px;
  padding: 5px 12px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  color: var(--md-on-surface);
  transition:
    background var(--dur-state) var(--ease-state),
    transform var(--dur-spring-fast) var(--ease-spring-fast),
    border-radius var(--dur-spring) var(--ease-spring);
}

.pe-chip:hover {
  background: var(--md-surface-container-highest);
}

.pe-chip:active {
  transform: scale(0.95);
  border-radius: var(--md-shape-sm);
}

.pe-adv-toggle {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: 44px;
  padding: 2px 0;
  color: var(--md-primary);
  text-align: left;
}

.pe-chev {
  transition: transform var(--dur-spring) var(--ease-spring);
}

.pe-chev.is-open {
  transform: rotate(180deg);
}

.pe-adv-panel {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.pe-save {
  flex: 1;
}
</style>
