<template>
  <M3Sheet
    :model-value="modelValue"
    title="Main Profile (Global)"
    subtitle="System-wide identity • Works alongside Per-App overrides"
    full-height
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <!-- Global Enable Card -->
    <article class="gp-card">
      <div class="gp-row">
        <div class="gp-copy">
          <span class="t-title-md gp-title">Global System Spoofing</span>
          <span class="t-body-sm gp-sub">
            Turn off anytime to run in Per-App Only mode. Core system &amp; root managers are always
            protected.
          </span>
        </div>
        <M3Switch v-model="enabled" size="md" />
      </div>
    </article>

    <!-- Selected Phone Card -->
    <article class="gp-card">
      <div class="gp-row">
        <div class="gp-phone-left">
          <div class="gp-phone-ico">
            <span class="material-symbols-outlined" style="font-size: 20px" aria-hidden="true">
              smartphone
            </span>
          </div>
          <div class="gp-copy">
            <span class="t-label-md gp-kicker">SELECTED PROFILE</span>
            <span class="t-title-md gp-title truncate">{{ activeLabel }}</span>
          </div>
        </div>
        <button
          type="button"
          class="st-pill-btn st-pill-btn--secondary"
          @click="devicePickerOpen = true"
        >
          Change
        </button>
      </div>
    </article>

    <!-- Carrier & Region -->
    <article class="gp-card">
      <div class="gp-row">
        <div class="gp-copy">
          <span class="t-title-md gp-title">Global Carrier &amp; Region</span>
          <span class="t-body-sm gp-sub">
            {{
              hasCarrier
                ? `${carrier.carrierName} • ${carrier.country.toUpperCase()} • ${carrier.timezone || 'Default TZ'}`
                : 'Optional: spoof SIM operator, locale & timezone globally'
            }}
          </span>
        </div>
        <div class="gp-actions">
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

    <!-- Editable Core Props -->
    <article class="gp-card">
      <h3 class="t-title-md gp-title">Build Properties</h3>
      <div class="gp-grid">
        <div class="gp-field">
          <label class="t-label-md gp-label">Brand</label>
          <input v-model="form.brand" type="text" class="st-input" placeholder="google" />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">Model</label>
          <input v-model="form.model" type="text" class="st-input" placeholder="Pixel 9 Pro XL" />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">Device / Codename</label>
          <input v-model="form.device" type="text" class="st-input" placeholder="komodo" />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">Manufacturer</label>
          <input v-model="form.manufacturer" type="text" class="st-input" placeholder="Google" />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">Android Version</label>
          <input v-model="form.android_version" type="text" class="st-input" placeholder="15" />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">Security Patch</label>
          <input
            v-model="form.security_patch"
            type="text"
            class="st-input"
            placeholder="2025-11-05"
          />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">SoC Platform</label>
          <input v-model="form.soc_platform" type="text" class="st-input" placeholder="zumapro" />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">Serial</label>
          <div class="gp-inline">
            <input
              v-model="form.serial"
              type="text"
              class="st-input t-mono-sm"
              placeholder="Optional or ${RANDOM_SERIAL}"
            />
            <button
              type="button"
              class="st-pill-btn st-pill-btn--secondary gp-gen-btn"
              @click="form.serial = generateRandomSerial()"
            >
              Dice
            </button>
          </div>
        </div>
      </div>
      <div class="gp-field">
        <label class="t-label-md gp-label">Build Fingerprint</label>
        <textarea v-model="form.fingerprint" rows="2" class="st-textarea" />
      </div>
      <div class="gp-grid">
        <div class="gp-field">
          <label class="t-label-md gp-label">Density (DPI)</label>
          <input v-model="dpiInput" type="number" class="st-input tabular" placeholder="480" />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">First API Level</label>
          <input v-model="firstApiInput" type="number" class="st-input tabular" placeholder="34" />
        </div>
      </div>
      <div class="gp-field">
        <label class="t-label-md gp-label">Vendor Fingerprint</label>
        <textarea
          v-model="form.vendor_fingerprint"
          rows="2"
          class="st-textarea"
          placeholder="Optional ro.vendor.build.fingerprint"
        />
      </div>
    </article>

    <!-- Region, Locale & Pure-Zygisk Binder Shields -->
    <article class="gp-card">
      <div class="gp-copy">
        <h3 class="t-title-md gp-title">Region &amp; Pure-Zygisk Shields</h3>
        <p class="t-body-sm gp-sub">
          Enforce Java Locale/TimeZone and hide VPN / ADB / sideload installer via native Binder
          hooks (no LSPosed).
        </p>
      </div>
      <div class="gp-grid">
        <div class="gp-field">
          <label class="t-label-md gp-label">Locale Tag</label>
          <input v-model="form.locale" type="text" class="st-input" placeholder="en-US" />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">Timezone ID</label>
          <input
            v-model="form.timezone"
            type="text"
            class="st-input"
            placeholder="America/New_York"
          />
        </div>
      </div>
      <div class="gp-row">
        <div class="gp-copy">
          <h4 class="t-title-sm gp-title">Hide VPN Transport</h4>
          <p class="t-body-sm gp-sub">Strip TRANSPORT_VPN from ConnectivityManager</p>
        </div>
        <M3Switch v-model="form.hide_vpn" size="md" />
      </div>
      <div class="gp-row">
        <div class="gp-copy">
          <h4 class="t-title-sm gp-title">Hide ADB &amp; Dev Mode</h4>
          <p class="t-body-sm gp-sub">Return 0 for adb_enabled &amp; development_settings</p>
        </div>
        <M3Switch v-model="form.hide_adb" size="md" />
      </div>
      <div class="gp-row">
        <div class="gp-copy">
          <h4 class="t-title-sm gp-title">Spoof Play Store Installer</h4>
          <p class="t-body-sm gp-sub">Report com.android.vending to apps</p>
        </div>
        <M3Switch v-model="spoofInstallerPlay" size="md" />
      </div>
      <div class="gp-row">
        <div class="gp-copy">
          <h4 class="t-title-sm gp-title">Full Browser &amp; WebView Shield</h4>
          <p class="t-body-sm gp-sub">Spoof WebGL/Vulkan GPU, uname(), /proc &amp; HTTP UA</p>
        </div>
        <M3Switch v-model="form.browser_spoof" size="md" />
      </div>
      <div v-if="form.browser_spoof" class="gp-grid">
        <div class="gp-field">
          <label class="t-label-md gp-label">GPU Vendor</label>
          <input
            v-model="form.gpu_vendor"
            type="text"
            class="st-input"
            placeholder="Auto (SoC-matched)"
          />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">GPU Renderer</label>
          <input
            v-model="form.gpu_renderer"
            type="text"
            class="st-input"
            placeholder="Auto (Adreno / Mali)"
          />
        </div>
      </div>
      <div class="gp-field">
        <label class="t-label-md gp-label">Live Android ID (No-Reboot)</label>
        <div class="gp-inline">
          <input
            v-model="form.android_id"
            type="text"
            maxlength="32"
            class="st-input t-mono-md"
            placeholder="16-hex or ${RANDOM_HEX:16}"
          />
          <button
            type="button"
            class="st-pill-btn st-pill-btn--secondary gp-gen-btn"
            @click="form.android_id = generateRandomSsaid()"
          >
            Dice
          </button>
        </div>
      </div>
      <div class="gp-row">
        <div class="gp-copy">
          <h4 class="t-title-sm gp-title">Force Denylist Unmount</h4>
          <p class="t-body-sm gp-sub">Extra mount-namespace hiding globally</p>
        </div>
        <M3Switch v-model="form.force_denylist_unmount" size="md" />
      </div>
      <div class="gp-row">
        <div class="gp-copy">
          <h4 class="t-title-sm gp-title">Companion Resetprop Fallback</h4>
          <p class="t-body-sm gp-sub">Global fallback for strict property checks</p>
        </div>
        <M3Switch v-model="form.companion_resetprop" size="md" />
      </div>
    </article>

    <!-- Hardware, Memory, Graphics & Location -->
    <article class="gp-card">
      <div class="gp-copy">
        <h3 class="t-title-md gp-title">Hardware, Memory &amp; GPS Location</h3>
        <p class="t-body-sm gp-sub">
          Spoof RAM, storage, battery, kernel boot_id, Wi-Fi MAC, Vulkan IDs &amp; GPS globally.
        </p>
      </div>
      <div class="gp-grid">
        <div class="gp-field">
          <label class="t-label-md gp-label">RAM (GB)</label>
          <input v-model="ramGbInput" type="number" class="st-input tabular" placeholder="16" />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">Storage (GB)</label>
          <input
            v-model="storageGbInput"
            type="number"
            class="st-input tabular"
            placeholder="512"
          />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">Battery (mAh)</label>
          <input
            v-model="batteryMahInput"
            type="number"
            class="st-input tabular"
            placeholder="5000"
          />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">Uptime (secs)</label>
          <input v-model="uptimeInput" type="number" class="st-input tabular" placeholder="Auto" />
        </div>
      </div>
      <div class="gp-field">
        <label class="t-label-md gp-label">Wi-Fi MAC Address</label>
        <div class="gp-inline">
          <input
            v-model="form.wifi_mac"
            type="text"
            class="st-input t-mono-sm"
            placeholder="02:xx:xx:xx:xx:xx or ${RANDOM_MAC}"
          />
          <button
            type="button"
            class="st-pill-btn st-pill-btn--secondary gp-gen-btn"
            @click="form.wifi_mac = generateRandomWifiMac()"
          >
            Dice
          </button>
        </div>
      </div>
      <div class="gp-field">
        <label class="t-label-md gp-label">Kernel Boot ID</label>
        <div class="gp-inline">
          <input
            v-model="form.boot_id"
            type="text"
            class="st-input t-mono-sm"
            placeholder="UUID or ${RANDOM_UUID}"
          />
          <button
            type="button"
            class="st-pill-btn st-pill-btn--secondary gp-gen-btn"
            @click="form.boot_id = generateRandomBootId()"
          >
            Dice
          </button>
        </div>
      </div>
      <div class="gp-field">
        <label class="t-label-md gp-label">OpenGL ES Version</label>
        <input
          v-model="form.gl_version"
          type="text"
          class="st-input t-mono-sm"
          placeholder="OpenGL ES 3.2 V@0800.0"
        />
      </div>
      <div class="gp-grid">
        <div class="gp-field">
          <label class="t-label-md gp-label">Vulkan Vendor ID</label>
          <input
            v-model="form.vulkan_vendor_id"
            type="text"
            class="st-input t-mono-sm"
            placeholder="0x5143"
          />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">Vulkan Device ID</label>
          <input
            v-model="form.vulkan_device_id"
            type="text"
            class="st-input t-mono-sm"
            placeholder="0x43051000"
          />
        </div>
      </div>
      <div class="gp-grid">
        <div class="gp-field">
          <label class="t-label-md gp-label">GPS Latitude</label>
          <input
            v-model="latInput"
            type="number"
            step="any"
            class="st-input tabular"
            placeholder="40.7128"
          />
        </div>
        <div class="gp-field">
          <label class="t-label-md gp-label">GPS Longitude</label>
          <input
            v-model="lonInput"
            type="number"
            step="any"
            class="st-input tabular"
            placeholder="-74.0060"
          />
        </div>
      </div>
      <div class="excl-chips">
        <button type="button" class="excl-chip t-label-md" @click="setCoords(40.7128, -74.006)">
          New York
        </button>
        <button type="button" class="excl-chip t-label-md" @click="setCoords(51.5074, -0.1278)">
          London
        </button>
        <button type="button" class="excl-chip t-label-md" @click="setCoords(35.6762, 139.6503)">
          Tokyo
        </button>
        <button type="button" class="excl-chip t-label-md" @click="setCoords(1.3521, 103.8198)">
          Singapore
        </button>
        <button
          v-if="latInput || lonInput"
          type="button"
          class="excl-chip t-label-md"
          @click="clearCoords"
        >
          Clear GPS
        </button>
      </div>
      <button
        v-if="hasAnyRandomTokens"
        type="button"
        class="st-pill-btn st-pill-btn--secondary"
        @click="freezeAllTokens"
      >
        Freeze ${RANDOM_*} Tokens Now
      </button>
    </article>

    <!-- Widevine DRM Security Level -->
    <article class="gp-card">
      <div class="gp-copy">
        <h3 class="t-title-md gp-title">Widevine DRM Level</h3>
        <p class="t-body-sm gp-sub">
          Force Widevine MediaDrm security level globally across non-excluded apps.
        </p>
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

    <!-- Excluded Packages Summary -->
    <article class="gp-card">
      <h3 class="t-title-md gp-title">Excluded Packages ({{ excludedPackages.length }})</h3>
      <p class="t-body-sm gp-sub">
        Apps listed here bypass the Global Profile and keep real hardware properties. You can also
        toggle exclusion per app in the Apps tab.
      </p>
      <div v-if="excludedPackages.length > 0" class="excl-chips">
        <button
          v-for="pkg in excludedPackages"
          :key="pkg"
          type="button"
          class="excl-chip t-mono-sm"
          @click="removeExclusion(pkg)"
        >
          <span>{{ pkg }}</span>
          <span class="material-symbols-outlined" style="font-size: 14px">close</span>
        </button>
      </div>
    </article>

    <template #footer>
      <button
        type="button"
        class="st-pill-btn st-pill-btn--surface st-pill-btn--lg"
        @click="$emit('update:modelValue', false)"
      >
        Cancel
      </button>
      <button
        type="button"
        class="st-pill-btn st-pill-btn--primary st-pill-btn--lg gp-save"
        :disabled="saving"
        @click="onSave"
      >
        {{ saving ? 'Saving...' : 'Save Main Profile' }}
      </button>
    </template>

    <DevicePickerSheet
      v-model="devicePickerOpen"
      title="Select Main Profile Phone"
      @select="onPickDevice"
    />

    <CarrierPickerSheet v-model="carrierPickerOpen" @select="onPickCarrier" />
  </M3Sheet>
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import M3Sheet from '../m3/M3Sheet.vue'
import M3Switch from '../m3/M3Switch.vue'
import M3Segmented from '../m3/M3Segmented.vue'
import DevicePickerSheet, { type DevicePickResult } from '../m3/DevicePickerSheet.vue'
import CarrierPickerSheet from '../m3/CarrierPickerSheet.vue'
import { useConfigStore } from '../../stores/config'
import type { GlobalConfig } from '../../types'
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

const props = defineProps<{ modelValue: boolean }>()
const emit = defineEmits<{ 'update:modelValue': [value: boolean] }>()

const configStore = useConfigStore()

const enabled = ref(false)
const templateRef = ref('')
const excludedPackages = ref<string[]>([])
const saving = ref(false)
const devicePickerOpen = ref(false)
const carrierPickerOpen = ref(false)
const drmLevel = ref('')
const dpiInput = ref('')
const firstApiInput = ref('')
const ramGbInput = ref('')
const storageGbInput = ref('')
const batteryMahInput = ref('')
const uptimeInput = ref('')
const latInput = ref('')
const lonInput = ref('')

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
  serial: '',
  soc_model: '',
  soc_platform: '',
  build_id: '',
  display_id: '',
  incremental: '',
  marketname: '',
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
  force_denylist_unmount: false,
  companion_resetprop: false,
})
const spoofInstallerPlay = ref(false)
const preservedExtras = ref<{
  sdk_int?: GlobalConfig['sdk_int']
  hardware?: string
  board?: string
  name?: string
  characteristics?: string
  hide_maps?: string[]
}>({})

const rawProps = ref('')
const carrier = reactive<CarrierState>({
  carrierName: '',
  plmn: '',
  country: '',
  timezone: '',
  locale: '',
})

const hasCarrier = computed(() => hasCarrierState(carrier))
const activeLabel = computed(
  () => templateRef.value || form.marketname || form.model || 'Not Selected'
)

function hydrate() {
  const g = configStore.globalConfig
  enabled.value = Boolean(g?.enabled)
  templateRef.value = g?.template || ''
  excludedPackages.value = [...(g?.exclude_packages || [])]

  const base = g?.template ? configStore.getTemplate(g.template) : null
  const merged = { ...(base || {}), ...(g || {}) }

  form.brand = merged.brand || ''
  form.manufacturer = merged.manufacturer || ''
  form.model = merged.model || ''
  form.device = merged.device || ''
  form.product = merged.product || ''
  form.fingerprint = merged.fingerprint || ''
  form.vendor_fingerprint = merged.vendor_fingerprint || ''
  form.android_version = merged.android_version || ''
  form.security_patch = merged.security_patch || ''
  form.serial = merged.serial || ''
  form.soc_model = merged.soc_model || ''
  form.soc_platform = merged.soc_platform || ''
  drmLevel.value = merged.drm_security_level ? String(merged.drm_security_level) : ''
  form.build_id = merged.build_id || ''
  form.display_id = merged.display_id || ''
  form.incremental = merged.incremental || ''
  form.marketname = merged.marketname || ''

  const c = extractCarrierState(merged.custom_props)
  carrier.carrierName = c.carrierName
  carrier.plmn = c.plmn
  carrier.country = c.country
  carrier.timezone = c.timezone
  carrier.locale = c.locale
  form.locale = merged.locale || c.locale || ''
  form.timezone = merged.timezone || c.timezone || ''
  dpiInput.value = merged.dpi ? String(merged.dpi) : ''
  firstApiInput.value = merged.first_api_level ? String(merged.first_api_level) : ''
  form.hide_vpn = Boolean(merged.hide_vpn)
  form.hide_adb = Boolean(merged.hide_adb)
  form.browser_spoof = Boolean(merged.browser_spoof)
  form.gpu_vendor = merged.gpu_vendor || ''
  form.gpu_renderer = merged.gpu_renderer || ''
  form.gl_version = merged.gl_version || ''
  form.vulkan_vendor_id = merged.vulkan_vendor_id || ''
  form.vulkan_device_id = merged.vulkan_device_id || ''
  form.boot_id = merged.boot_id || ''
  form.wifi_mac = merged.wifi_mac || ''
  form.android_id = merged.android_id || ''
  ramGbInput.value = merged.ram_gb ? String(merged.ram_gb) : ''
  storageGbInput.value = merged.storage_gb ? String(merged.storage_gb) : ''
  batteryMahInput.value = merged.battery_mah ? String(merged.battery_mah) : ''
  uptimeInput.value = merged.uptime_secs !== undefined ? String(merged.uptime_secs) : ''
  latInput.value = merged.location_lat !== undefined ? String(merged.location_lat) : ''
  lonInput.value = merged.location_lon !== undefined ? String(merged.location_lon) : ''
  form.force_denylist_unmount = Boolean(merged.force_denylist_unmount)
  form.companion_resetprop = Boolean(merged.companion_resetprop)
  spoofInstallerPlay.value = merged.spoof_installer === 'com.android.vending'
  rawProps.value = extractNonCarrierPropsText(merged.custom_props)
  preservedExtras.value = {
    sdk_int: merged.sdk_int,
    hardware: merged.hardware,
    board: merged.board,
    name: merged.name,
    characteristics: merged.characteristics,
    hide_maps: merged.hide_maps ? [...merged.hide_maps] : undefined,
  }
}

watch(
  () => props.modelValue,
  (open) => {
    if (open) hydrate()
  }
)

async function onPickDevice(result: DevicePickResult) {
  if (result.source !== 'saved') {
    if (!configStore.getTemplate(result.name)) {
      await configStore.setTemplate(result.name, result.template)
    }
  }
  templateRef.value = result.name
  const t = result.template
  form.brand = t.brand || ''
  form.manufacturer = t.manufacturer || ''
  form.model = t.model || ''
  form.device = t.device || ''
  form.product = t.product || ''
  form.fingerprint = t.fingerprint || ''
  form.vendor_fingerprint = t.vendor_fingerprint || ''
  form.android_version = t.android_version || ''
  form.security_patch = t.security_patch || ''
  form.serial = t.serial || ''
  form.soc_model = t.soc_model || ''
  form.soc_platform = t.soc_platform || ''
  drmLevel.value = t.drm_security_level ? String(t.drm_security_level) : ''
  form.build_id = t.build_id || ''
  form.display_id = t.display_id || ''
  form.incremental = t.incremental || ''
  form.marketname = t.marketname || ''
  dpiInput.value = t.dpi ? String(t.dpi) : ''
  firstApiInput.value = t.first_api_level ? String(t.first_api_level) : ''
  if (t.browser_spoof !== undefined) form.browser_spoof = Boolean(t.browser_spoof)
  if (t.gpu_vendor) form.gpu_vendor = t.gpu_vendor
  if (t.gpu_renderer) form.gpu_renderer = t.gpu_renderer
  if (t.gl_version) form.gl_version = t.gl_version
  if (t.vulkan_vendor_id) form.vulkan_vendor_id = t.vulkan_vendor_id
  if (t.vulkan_device_id) form.vulkan_device_id = t.vulkan_device_id
  if (t.boot_id) form.boot_id = t.boot_id
  if (t.wifi_mac) form.wifi_mac = t.wifi_mac
  if (t.android_id) form.android_id = t.android_id
  if (t.ram_gb) ramGbInput.value = String(t.ram_gb)
  if (t.storage_gb) storageGbInput.value = String(t.storage_gb)
  if (t.battery_mah) batteryMahInput.value = String(t.battery_mah)
  preservedExtras.value = {
    sdk_int: t.sdk_int,
    hardware: t.hardware,
    board: t.board,
    name: t.name,
    characteristics: t.characteristics,
    hide_maps: t.hide_maps ? [...t.hide_maps] : preservedExtras.value.hide_maps,
  }
  enabled.value = true
  showToast(`Selected ${result.name}`)
}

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
  showToast('Random tokens frozen into fixed IDs', 'success')
}

function removeExclusion(pkg: string) {
  excludedPackages.value = excludedPackages.value.filter((p) => p !== pkg)
}

async function onSave() {
  saving.value = true
  try {
    carrier.locale = form.locale.trim()
    carrier.timezone = form.timezone.trim()
    const customProps = mergeCarrierAndRawProps(carrier, rawProps.value)
    const extras = preservedExtras.value
    const next: GlobalConfig = {
      enabled: enabled.value,
      ...(extras.sdk_int !== undefined ? { sdk_int: extras.sdk_int } : {}),
      ...(extras.hardware ? { hardware: extras.hardware } : {}),
      ...(extras.board ? { board: extras.board } : {}),
      ...(extras.name ? { name: extras.name } : {}),
      ...(extras.characteristics ? { characteristics: extras.characteristics } : {}),
      ...(extras.hide_maps && extras.hide_maps.length > 0 ? { hide_maps: extras.hide_maps } : {}),
      ...(templateRef.value ? { template: templateRef.value } : {}),
      ...(excludedPackages.value.length > 0 ? { exclude_packages: excludedPackages.value } : {}),
      ...(form.brand.trim() ? { brand: form.brand.trim() } : {}),
      ...(form.manufacturer.trim() ? { manufacturer: form.manufacturer.trim() } : {}),
      ...(form.model.trim() ? { model: form.model.trim() } : {}),
      ...(form.device.trim() ? { device: form.device.trim() } : {}),
      ...(form.product.trim() ? { product: form.product.trim() } : {}),
      ...(form.fingerprint.trim() ? { fingerprint: form.fingerprint.trim() } : {}),
      ...(form.vendor_fingerprint.trim()
        ? { vendor_fingerprint: form.vendor_fingerprint.trim() }
        : {}),
      ...(form.android_version.trim() ? { android_version: form.android_version.trim() } : {}),
      ...(form.security_patch.trim() ? { security_patch: form.security_patch.trim() } : {}),
      ...(form.serial.trim() ? { serial: form.serial.trim() } : {}),
      ...(form.soc_model.trim() ? { soc_model: form.soc_model.trim() } : {}),
      ...(form.soc_platform.trim() ? { soc_platform: form.soc_platform.trim() } : {}),
      ...(drmLevel.value === 'L1' || drmLevel.value === 'L3'
        ? { drm_security_level: drmLevel.value }
        : {}),
      ...(form.build_id.trim() ? { build_id: form.build_id.trim() } : {}),
      ...(form.display_id.trim() ? { display_id: form.display_id.trim() } : {}),
      ...(form.incremental.trim() ? { incremental: form.incremental.trim() } : {}),
      ...(form.marketname.trim() ? { marketname: form.marketname.trim() } : {}),
      ...(form.locale.trim() ? { locale: form.locale.trim() } : {}),
      ...(form.timezone.trim() ? { timezone: form.timezone.trim() } : {}),
      ...(Number(dpiInput.value) >= 120 && Number(dpiInput.value) <= 640
        ? { dpi: Math.round(Number(dpiInput.value)) }
        : {}),
      ...(Number(firstApiInput.value) > 0
        ? { first_api_level: Math.round(Number(firstApiInput.value)) }
        : {}),
      ...(form.hide_vpn ? { hide_vpn: true } : {}),
      ...(form.hide_adb ? { hide_adb: true } : {}),
      ...(form.browser_spoof ? { browser_spoof: true } : {}),
      ...(form.gpu_vendor.trim() ? { gpu_vendor: form.gpu_vendor.trim() } : {}),
      ...(form.gpu_renderer.trim() ? { gpu_renderer: form.gpu_renderer.trim() } : {}),
      ...(form.gl_version.trim() ? { gl_version: form.gl_version.trim() } : {}),
      ...(form.vulkan_vendor_id.trim() ? { vulkan_vendor_id: form.vulkan_vendor_id.trim() } : {}),
      ...(form.vulkan_device_id.trim() ? { vulkan_device_id: form.vulkan_device_id.trim() } : {}),
      ...(form.boot_id.trim() ? { boot_id: form.boot_id.trim() } : {}),
      ...(form.wifi_mac.trim() ? { wifi_mac: form.wifi_mac.trim() } : {}),
      ...(form.android_id.trim() ? { android_id: form.android_id.trim() } : {}),
      ...(Number(ramGbInput.value) > 0 ? { ram_gb: Math.round(Number(ramGbInput.value)) } : {}),
      ...(Number(storageGbInput.value) > 0
        ? { storage_gb: Math.round(Number(storageGbInput.value)) }
        : {}),
      ...(Number(batteryMahInput.value) >= 500
        ? { battery_mah: Math.round(Number(batteryMahInput.value)) }
        : {}),
      ...(uptimeInput.value.trim() !== '' && Number(uptimeInput.value) >= 0
        ? { uptime_secs: Math.round(Number(uptimeInput.value)) }
        : {}),
      ...(latInput.value.trim() !== '' &&
      Number.isFinite(Number(latInput.value)) &&
      Number(latInput.value) >= -90 &&
      Number(latInput.value) <= 90
        ? { location_lat: Number(latInput.value) }
        : {}),
      ...(lonInput.value.trim() !== '' &&
      Number.isFinite(Number(lonInput.value)) &&
      Number(lonInput.value) >= -180 &&
      Number(lonInput.value) <= 180
        ? { location_lon: Number(lonInput.value) }
        : {}),
      ...(form.force_denylist_unmount ? { force_denylist_unmount: true } : {}),
      ...(form.companion_resetprop ? { companion_resetprop: true } : {}),
      ...(spoofInstallerPlay.value ? { spoof_installer: 'com.android.vending' } : {}),
      ...(customProps ? { custom_props: customProps } : {}),
    }
    await configStore.setGlobalConfig(next)
    showToast('Main Profile updated', 'success')
    emit('update:modelValue', false)
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to save Main Profile', 'error')
  } finally {
    saving.value = false
  }
}
</script>

<style scoped>
.gp-card {
  border-radius: var(--md-shape-lg);
  background: var(--md-surface-container-low);
  border: 1px solid var(--md-outline-subtle);
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.gp-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.gp-phone-left {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
  flex: 1;
}

.gp-phone-ico {
  width: 44px;
  height: 44px;
  border-radius: 16px 16px 16px 6px;
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.gp-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  flex: 1;
}

.gp-kicker {
  color: var(--md-primary);
}

.gp-title {
  margin: 0;
  color: var(--md-on-surface);
}

.gp-sub {
  margin: 0;
  color: var(--md-on-surface-variant);
}

.gp-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.gp-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.gp-field {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.gp-label {
  color: var(--md-on-surface-variant);
}

.excl-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.excl-chip {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-height: 32px;
  padding: 5px 12px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  color: var(--md-on-surface);
}

.gp-inline {
  display: flex;
  align-items: center;
  gap: 6px;
}

.gp-inline .st-input {
  flex: 1;
  min-width: 0;
}

.gp-gen-btn {
  padding: 8px 12px;
  flex-shrink: 0;
}

.gp-save {
  flex: 1;
}
</style>
