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
          <input
            v-model="form.serial"
            type="text"
            class="st-input t-mono-sm"
            placeholder="Optional"
          />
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
        <input
          v-model="form.android_id"
          type="text"
          maxlength="16"
          class="st-input t-mono-md"
          placeholder="Optional 16-hex instant SSAID"
        />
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
  android_id: '',
  force_denylist_unmount: false,
  companion_resetprop: false,
})
const spoofInstallerPlay = ref(false)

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
  form.android_id = merged.android_id || ''
  form.force_denylist_unmount = Boolean(merged.force_denylist_unmount)
  form.companion_resetprop = Boolean(merged.companion_resetprop)
  spoofInstallerPlay.value = merged.spoof_installer === 'com.android.vending'
  rawProps.value = extractNonCarrierPropsText(merged.custom_props)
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
  if (t.dpi) dpiInput.value = String(t.dpi)
  if (t.first_api_level) firstApiInput.value = String(t.first_api_level)
  if (t.browser_spoof !== undefined) form.browser_spoof = Boolean(t.browser_spoof)
  if (t.gpu_vendor) form.gpu_vendor = t.gpu_vendor
  if (t.gpu_renderer) form.gpu_renderer = t.gpu_renderer
  if (t.android_id) form.android_id = t.android_id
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

function removeExclusion(pkg: string) {
  excludedPackages.value = excludedPackages.value.filter((p) => p !== pkg)
}

async function onSave() {
  saving.value = true
  try {
    if (form.locale.trim()) carrier.locale = form.locale.trim()
    if (form.timezone.trim()) carrier.timezone = form.timezone.trim()
    const customProps = mergeCarrierAndRawProps(carrier, rawProps.value)
    const next: GlobalConfig = {
      enabled: enabled.value,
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
      ...(form.android_id.trim() ? { android_id: form.android_id.trim().toLowerCase() } : {}),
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
  border-radius: 16px;
  background: var(--md-surface-container-low);
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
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
  width: 40px;
  height: 40px;
  border-radius: 12px;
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
  gap: 4px;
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
  gap: 4px;
  padding: 5px 10px;
  border-radius: 9999px;
  background: var(--md-surface-container-high);
  color: var(--md-on-surface);
}

.gp-save {
  flex: 1;
}
</style>
