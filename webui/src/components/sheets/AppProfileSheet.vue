<template>
  <M3Sheet v-model="open" :title="app?.appName || packageName" :subtitle="packageName" full-height>
    <!-- Spoofing Scope Control -->
    <section class="sheet-block">
      <div class="hx-section-label">{{ t('app_sheet.mode_section') }}</div>

      <div v-if="configStore.isGlobalEnabled" class="scope-box">
        <M3Segmented v-model="mode" :options="globalModeOptions" />
        <p class="scope-caption">
          <template v-if="mode === 'global'">
            Inherits Global profile ({{
              configStore.getGlobalDeviceSummary() || 'Not configured'
            }}).
          </template>
          <template v-else-if="mode === 'custom'">
            Overrides Global with a dedicated identity for this app.
          </template>
          <template v-else>
            Bypasses Global spoofing — app sees your real device hardware.
          </template>
        </p>
      </div>

      <div v-else class="hx-group">
        <div class="hx-row">
          <div class="hx-row-icon" :class="mode === 'custom' ? 'hx-row-icon--primary' : ''">
            <ShieldCheck :size="20" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">{{ t('app_sheet.spoof_toggle') }}</span>
            <span class="hx-row-sub">{{ t('app_sheet.spoof_toggle_sub') }}</span>
          </div>
          <M3Switch
            :model-value="mode === 'custom'"
            aria-label="Spoof this app"
            @change="onPerAppOnlyToggle"
          />
        </div>
      </div>
    </section>

    <!-- Device Identity (when Custom mode is active) -->
    <section v-if="mode === 'custom'" class="sheet-block">
      <div class="hx-section-label">{{ t('app_sheet.device_section') }}</div>
      <div class="hx-card device-card">
        <div class="device-card-head">
          <div class="hx-row-icon hx-row-icon--primary">
            <Smartphone :size="20" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">
              {{ form.marketname || form.model || t('app_sheet.no_device') }}
            </span>
            <span class="hx-row-sub mono">
              <template v-if="form.brand || form.device">
                {{ form.brand || '—' }} · {{ form.model || '—' }} · {{ form.device || '—' }}
              </template>
              <template v-else>
                Pick from Saved, 16 Flagships, or 54,827 certified devices
              </template>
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
            {{ t('app_sheet.choose_device') }}
          </button>
          <button type="button" class="hx-btn hx-btn--tonal hx-btn--sm" @click="pickRandomFlagship">
            <Shuffle :size="16" />
            {{ t('app_sheet.randomize') }}
          </button>
        </div>

        <div class="field-grid-2">
          <label class="hx-field">
            <span class="hx-field-label">Brand</span>
            <input v-model="form.brand" class="hx-input" placeholder="e.g. samsung" />
          </label>
          <label class="hx-field">
            <span class="hx-field-label">Model</span>
            <input v-model="form.model" class="hx-input mono" placeholder="e.g. SM-S938B" />
          </label>
        </div>
      </div>
    </section>

    <!-- Network, Carrier & Region (when Custom mode is active) -->
    <section v-if="mode === 'custom'" class="sheet-block">
      <div class="hx-section-label">{{ t('app_sheet.network_section') }}</div>
      <div class="hx-card device-card">
        <div class="device-card-head">
          <div class="hx-row-icon" :class="carrierActive ? 'hx-row-icon--primary' : ''">
            <Globe :size="20" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">
              {{
                carrierActive
                  ? `${carrier.carrierName || 'Custom SIM'} (${carrier.country.toUpperCase() || '--'})`
                  : t('app_sheet.network_real')
              }}
            </span>
            <span v-if="carrierActive" class="hx-row-sub mono">
              PLMN {{ carrier.plmn || '—' }} · {{ carrier.locale || '—' }} ·
              {{ carrier.timezone || '—' }}
            </span>
            <span v-else class="hx-row-sub">
              Override SIM operator, country ISO, timezone & locale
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
            {{ t('app_sheet.pick_carrier') }}
          </button>
          <button
            v-if="carrierActive"
            type="button"
            class="hx-btn hx-btn--outlined hx-btn--sm"
            @click="clearCarrier"
          >
            {{ t('common.clear') }}
          </button>
        </div>
      </div>
    </section>

    <!-- Per-App Android ID (SSAID) — Available for ANY app -->
    <section class="sheet-block">
      <div class="hx-section-label">{{ t('app_sheet.ssaid_section') }}</div>
      <div class="hx-group">
        <div class="hx-row">
          <div class="hx-row-icon" :class="ssaidEnabled ? 'hx-row-icon--primary' : ''">
            <KeyRound :size="19" />
          </div>
          <div class="hx-row-body">
            <span class="hx-row-title">Spoof Android ID</span>
            <span class="hx-row-sub">{{ t('app_sheet.ssaid_sub') }}</span>
          </div>
          <M3Switch v-model="ssaidEnabled" aria-label="Spoof Android ID" @change="onSsaidToggle" />
        </div>

        <div v-if="ssaidEnabled" class="ssaid-box">
          <div class="ssaid-input-row">
            <input
              v-model="ssaidHex"
              class="hx-input mono"
              maxlength="16"
              placeholder="16-char lowercase hex"
              spellcheck="false"
            />
            <button
              type="button"
              class="hx-btn hx-btn--tonal hx-btn--sm"
              @click="ssaidHex = generateRandomSsaid()"
            >
              <Shuffle :size="15" />
              New
            </button>
          </div>
          <p v-if="ssaidStore.pendingReboot" class="inline-note">
            {{ t('app_sheet.ssaid_reboot') }}
          </p>
        </div>
      </div>
    </section>

    <!-- Collapsible Advanced Properties (when Custom mode is active) -->
    <section v-if="mode === 'custom'" class="sheet-block">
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
            <span class="hx-row-title">{{ t('app_sheet.advanced_title') }}</span>
            <span class="hx-row-sub">
              {{
                safetyReport.findings.length > 0
                  ? `${safetyReport.findings.length} safety warning(s)`
                  : t('app_sheet.advanced_sub')
              }}
            </span>
          </div>
          <ChevronDown
            :size="18"
            class="hx-row-trail chevron-rot"
            :class="{ rotated: advancedOpen }"
          />
        </button>

        <div v-if="advancedOpen" class="advanced-body">
          <div v-if="safetyReport.findings.length > 0" class="safety-banner">
            <AlertTriangle :size="16" />
            <div class="safety-banner-list">
              <div v-for="f in safetyReport.findings" :key="f.id">
                <strong class="mono">{{ f.field }}</strong
                >: {{ f.message }}
              </div>
            </div>
          </div>

          <div class="field-grid-2">
            <label class="hx-field">
              <span class="hx-field-label">Manufacturer</span>
              <input v-model="form.manufacturer" class="hx-input" placeholder="e.g. Samsung" />
            </label>
            <label class="hx-field">
              <span class="hx-field-label">Market Name</span>
              <input
                v-model="form.marketname"
                class="hx-input"
                placeholder="e.g. Galaxy S25 Ultra"
              />
            </label>
            <label class="hx-field">
              <span class="hx-field-label">Device Codename</span>
              <input v-model="form.device" class="hx-input mono" placeholder="e.g. pa3q" />
            </label>
            <label class="hx-field">
              <span class="hx-field-label">Product</span>
              <input v-model="form.product" class="hx-input mono" placeholder="e.g. pa3qxxx" />
            </label>
            <label class="hx-field">
              <span class="hx-field-label">Build ID</span>
              <input v-model="form.build_id" class="hx-input mono" placeholder="AP3A.240905.015" />
            </label>
            <label class="hx-field">
              <span class="hx-field-label">SoC Model</span>
              <input v-model="form.soc_model" class="hx-input mono" placeholder="SM8750" />
            </label>
            <label class="hx-field">
              <span class="hx-field-label">Android Version</span>
              <input v-model="form.android_version" class="hx-input mono" placeholder="15" />
            </label>
            <label class="hx-field">
              <span class="hx-field-label">DPI (120–640)</span>
              <input
                v-model="dpiText"
                type="number"
                min="120"
                max="640"
                class="hx-input mono"
                placeholder="Auto"
              />
            </label>
          </div>

          <label class="hx-field">
            <span class="hx-field-label">Build Fingerprint</span>
            <input
              v-model="form.fingerprint"
              class="hx-input mono"
              placeholder="brand/product/device:15/BUILD/INC:user/release-keys"
            />
          </label>

          <label class="hx-field">
            <span class="hx-field-label">Extra Custom Props (key=value per line)</span>
            <textarea
              v-model="extraPropsText"
              class="hx-textarea mono"
              placeholder="ro.product.vendor.model=SM-S938B"
            />
          </label>

          <div class="adv-switches">
            <div class="adv-switch-row">
              <div class="hx-row-body">
                <span class="hx-row-title">Force Denylist Unmount</span>
                <span class="hx-row-sub">Hide module mount traces for this process</span>
              </div>
              <M3Switch v-model="forceUnmount" aria-label="Force Denylist Unmount" />
            </div>
            <div class="adv-switch-row">
              <div class="hx-row-body">
                <span class="hx-row-title">Companion Resetprop (Hybrid)</span>
                <span class="hx-row-sub">Sync external getprop while app is foregrounded</span>
              </div>
              <M3Switch v-model="companionResetprop" aria-label="Companion Resetprop" />
            </div>
          </div>
        </div>
      </div>
    </section>

    <template #footer>
      <button type="button" class="hx-btn hx-btn--danger hx-btn--sm" @click="handleReset">
        {{ t('app_sheet.reset_app') }}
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
  AlertTriangle,
  ChevronDown,
  Globe,
  KeyRound,
  Radio,
  Search,
  ShieldCheck,
  Shuffle,
  SlidersHorizontal,
  Smartphone,
} from '@lucide/vue'
import M3Sheet from '../m3/M3Sheet.vue'
import M3Switch from '../m3/M3Switch.vue'
import M3Segmented from '../m3/M3Segmented.vue'
import DevicePickerSheet from '../m3/DevicePickerSheet.vue'
import CarrierPickerSheet, { type CarrierSelection } from '../m3/CarrierPickerSheet.vue'
import { useConfigStore } from '../../stores/config'
import { useSsaidStore } from '../../stores/ssaid'
import {
  extractCarrierState,
  extractNonCarrierPropsText,
  hasCarrierState,
  mergeCarrierAndRawProps,
  type CarrierState,
} from '../../utils/carrierProps'
import {
  generateRandomSsaid,
  isValidSsaid,
  pickRandomPreset,
  presetToTemplate,
} from '../../utils/offlinePresets'
import { evaluateDeviceSafety } from '../../utils/propSafety'
import { showToast } from '../../utils/toast'
import { useI18n } from '../../utils/i18n'
import type { AppConfig, DeviceInfo, InstalledApp } from '../../types'

const props = defineProps<{
  modelValue: boolean
  packageName: string
  app?: InstalledApp | null
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
}>()

const { t } = useI18n()
const configStore = useConfigStore()
const ssaidStore = useSsaidStore()

const open = computed({
  get: () => props.modelValue,
  set: (v: boolean) => emit('update:modelValue', v),
})

const mode = ref<string>('off')
const saving = ref(false)
const advancedOpen = ref(false)
const devicePickerOpen = ref(false)
const carrierPickerOpen = ref(false)

const form = reactive<DeviceInfo>({})
const dpiText = ref('')
const forceUnmount = ref(false)
const companionResetprop = ref(false)
const extraPropsText = ref('')

const carrier = reactive<CarrierState>({
  carrierName: '',
  plmn: '',
  country: '',
  timezone: '',
  locale: '',
})

const ssaidEnabled = ref(false)
const ssaidHex = ref('')

const globalModeOptions = computed(() => [
  { value: 'global', label: t('app_sheet.mode_global') },
  { value: 'custom', label: t('app_sheet.mode_custom') },
  { value: 'excluded', label: t('app_sheet.mode_exclude') },
])

const carrierActive = computed(() => hasCarrierState(carrier))

const currentDraftDevice = computed<DeviceInfo>(() => {
  const dpiNum = Number(dpiText.value)
  return {
    ...form,
    dpi: Number.isInteger(dpiNum) && dpiNum >= 120 && dpiNum <= 640 ? dpiNum : undefined,
    force_denylist_unmount: forceUnmount.value || undefined,
    companion_resetprop: companionResetprop.value || undefined,
    custom_props: mergeCarrierAndRawProps(carrier, extraPropsText.value),
  }
})

const safetyReport = computed(() => evaluateDeviceSafety(currentDraftDevice.value))

function resetFormFields() {
  for (const key of Object.keys(form) as (keyof DeviceInfo)[]) {
    delete form[key]
  }
  dpiText.value = ''
  forceUnmount.value = false
  companionResetprop.value = false
  extraPropsText.value = ''
  carrier.carrierName = ''
  carrier.plmn = ''
  carrier.country = ''
  carrier.timezone = ''
  carrier.locale = ''
}

function hydrateFromDevice(source?: DeviceInfo | null) {
  resetFormFields()
  if (!source) return
  Object.assign(form, source)
  dpiText.value = source.dpi ? String(source.dpi) : ''
  forceUnmount.value = Boolean(source.force_denylist_unmount)
  companionResetprop.value = Boolean(source.companion_resetprop)
  const c = extractCarrierState(source.custom_props)
  Object.assign(carrier, c)
  extraPropsText.value = extractNonCarrierPropsText(source.custom_props)
}

function loadAppState() {
  if (!props.packageName) return
  advancedOpen.value = false
  const direct = configStore.getAppConfig(props.packageName)
  const tplName = configStore.getAppTemplate(props.packageName)
  const tpl = tplName ? configStore.getTemplate(tplName) : undefined

  if (direct) {
    mode.value = 'custom'
    hydrateFromDevice(direct)
  } else if (tpl) {
    mode.value = 'custom'
    hydrateFromDevice(tpl)
  } else if (configStore.isGlobalEnabled) {
    mode.value = configStore.isPackageExcludedFromGlobal(props.packageName) ? 'excluded' : 'global'
    resetFormFields()
  } else {
    mode.value = 'off'
    resetFormFields()
  }

  const barePkg = props.packageName.split('@')[0]
  const existingSsaid = ssaidStore.targets.find((item) => item.package === barePkg)
  ssaidEnabled.value = Boolean(existingSsaid)
  ssaidHex.value = existingSsaid?.ssaid || ''
}

watch(
  () => [open.value, props.packageName],
  ([isOpen]) => {
    if (isOpen) loadAppState()
  },
  { immediate: true }
)

function onPerAppOnlyToggle(enabled: boolean) {
  mode.value = enabled ? 'custom' : 'off'
  if (enabled && !form.model && !form.brand) {
    pickRandomFlagship()
  }
}

function onSsaidToggle(enabled: boolean) {
  if (enabled && !isValidSsaid(ssaidHex.value)) {
    ssaidHex.value = generateRandomSsaid()
  }
}

function onDeviceSelected(payload: { device: DeviceInfo; label: string }) {
  const preservedCarrier = { ...carrier }
  const preservedExtra = extraPropsText.value
  hydrateFromDevice(payload.device)
  // Keep user's chosen carrier unless the picked device already defines one
  if (!hasCarrierState(carrier) && hasCarrierState(preservedCarrier)) {
    Object.assign(carrier, preservedCarrier)
  }
  if (!extraPropsText.value && preservedExtra) {
    extraPropsText.value = preservedExtra
  }
}

function pickRandomFlagship() {
  const preset = pickRandomPreset()
  onDeviceSelected({ device: presetToTemplate(preset), label: preset.displayName })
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

async function handleSave() {
  if (!props.packageName) return
  saving.value = true
  try {
    if (mode.value === 'custom') {
      const payload: AppConfig = {
        package: props.packageName,
        ...currentDraftDevice.value,
      }
      await configStore.setAppConfig(payload)
    } else if (mode.value === 'excluded') {
      await configStore.clearAppConfig(props.packageName)
      await configStore.setPackageGlobalExclusion(props.packageName, true)
    } else {
      // 'global' or 'off'
      await configStore.clearAppConfig(props.packageName)
      if (configStore.isPackageExcludedFromGlobal(props.packageName)) {
        await configStore.setPackageGlobalExclusion(props.packageName, false)
      }
    }

    const barePkg = props.packageName.split('@')[0]
    const existingSsaid = ssaidStore.targets.find((item) => item.package === barePkg)
    if (ssaidEnabled.value) {
      const normalized = ssaidHex.value.trim().toLowerCase()
      const finalHex = isValidSsaid(normalized) ? normalized : generateRandomSsaid()
      if (!existingSsaid || existingSsaid.ssaid !== finalHex) {
        await ssaidStore.setTarget(barePkg, finalHex)
      }
    } else if (existingSsaid) {
      await ssaidStore.removeTarget(barePkg)
    }

    showToast(t('common.saved'), 'success')
    open.value = false
  } catch (e) {
    showToast(e instanceof Error ? e.message : t('config.save_failed'), 'error')
  } finally {
    saving.value = false
  }
}

async function handleReset() {
  if (!props.packageName) return
  saving.value = true
  try {
    await configStore.clearAppConfig(props.packageName)
    if (configStore.isPackageExcludedFromGlobal(props.packageName)) {
      await configStore.setPackageGlobalExclusion(props.packageName, false)
    }
    const barePkg = props.packageName.split('@')[0]
    if (ssaidStore.targets.some((item) => item.package === barePkg)) {
      await ssaidStore.removeTarget(barePkg)
    }
    showToast('App reset to default')
    open.value = false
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

.scope-box {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.scope-caption {
  margin: 0 4px;
  font-size: 13px;
  color: var(--md-on-surface-variant);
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
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}

.field-grid-2 {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.ssaid-box {
  padding: 0 16px 16px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.ssaid-input-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.inline-note {
  margin: 0;
  font-size: 12px;
  color: var(--md-warning);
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

.safety-banner {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 12px;
  border-radius: var(--r-sm);
  background: var(--md-warning-container);
  color: var(--md-on-warning-container);
  font-size: 13px;
}

.safety-banner-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.adv-switches {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding-top: 4px;
}

.adv-switch-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}
</style>
