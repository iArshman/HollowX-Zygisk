<template>
  <div class="cfg-page">
    <!-- Native Contextual App Header -->
    <header class="cfg-header">
      <div class="cfg-header-left">
        <button
          type="button"
          class="st-icon-circle"
          aria-label="Back to Apps"
          @click="navStore.closeAppConfig()"
        >
          <span class="material-symbols-outlined" style="font-size: 20px" aria-hidden="true">
            arrow_back
          </span>
        </button>
        <div class="cfg-header-titles">
          <h1 class="t-headline-md cfg-title truncate">{{ app.appName }}</h1>
          <p class="t-mono-md cfg-pkg truncate">{{ app.packageName }}</p>
        </div>
      </div>

      <button
        type="button"
        class="relaunch-btn t-label-md"
        :disabled="relaunching"
        aria-label="Force stop and relaunch app"
        @click="onRelaunch"
      >
        <span class="material-symbols-outlined" style="font-size: 18px" aria-hidden="true">
          play_arrow
        </span>
        <span>{{ relaunching ? 'Restarting' : 'Relaunch' }}</span>
      </button>
    </header>

    <!-- Main Config Content -->
    <main class="cfg-main">
      <!-- 1. Identity Source: Compact Main Phone vs Custom Phone -->
      <section class="cfg-section">
        <span class="t-label-md cfg-kicker">WHICH PHONE IDENTITY</span>
        <div class="src-grid">
          <button
            type="button"
            class="src-card"
            :class="{ 'is-selected': identitySource === 'global' }"
            @click="identitySource = 'global'"
          >
            <span
              class="material-symbols-outlined src-ico"
              :class="{ 'is-filled': identitySource === 'global' }"
              style="font-size: 18px"
              aria-hidden="true"
            >
              {{ identitySource === 'global' ? 'check_circle' : 'public' }}
            </span>
            <div class="src-text">
              <div class="t-title-sm src-title truncate">Main Phone</div>
              <div class="t-body-sm src-sub truncate">{{ globalModelSubtitle }}</div>
            </div>
          </button>

          <button
            type="button"
            class="src-card"
            :class="{ 'is-selected': identitySource === 'custom' }"
            @click="identitySource = 'custom'"
          >
            <span
              class="material-symbols-outlined src-ico"
              :class="{ 'is-filled': identitySource === 'custom' }"
              style="font-size: 18px"
              aria-hidden="true"
            >
              {{ identitySource === 'custom' ? 'check_circle' : 'smartphone' }}
            </span>
            <div class="src-text">
              <div class="t-title-sm src-title truncate">Custom Phone</div>
              <div class="t-body-sm src-sub truncate">For this app</div>
            </div>
          </button>
        </div>

        <!-- Global Bypass Toggle (visible only in Main Phone mode when Global is active) -->
        <article
          v-if="identitySource === 'global' && configStore.isGlobalEnabled"
          class="cfg-card bypass-card"
        >
          <div class="toggle-row">
            <div class="toggle-copy">
              <span class="t-title-sm copy-title">Exclude from Global Spoofing</span>
              <span class="t-body-sm copy-sub">
                Let this app read your real hardware instead of the Main Profile.
              </span>
            </div>
            <M3Switch
              v-model="excludeFromGlobal"
              size="md"
              aria-label="Exclude app from global spoofing"
            />
          </div>
        </article>
      </section>

      <template v-if="identitySource === 'custom'">
        <!-- 2. Applied Template & Mode (Full vs Device ID) -->
        <article class="cfg-card">
          <header class="selected-head">
            <div class="selected-left">
              <div class="selected-icon">
                <span class="material-symbols-outlined" style="font-size: 20px" aria-hidden="true">
                  smartphone
                </span>
              </div>
              <div class="selected-titles">
                <span class="t-label-md selected-kicker">SELECTED PHONE</span>
                <h2 class="t-title-md selected-name truncate">{{ selectedPhoneLabel }}</h2>
              </div>
            </div>
            <button
              type="button"
              class="st-pill-btn st-pill-btn--secondary"
              @click="devicePickerOpen = true"
            >
              Change
            </button>
          </header>

          <!-- Full vs Device ID Segmented Pills -->
          <div class="mode-block">
            <span class="t-label-md field-label">Mode</span>
            <M3Segmented
              v-model="appMode"
              :options="[
                { value: 'full', label: 'Full' },
                { value: 'device-id', label: 'Device ID' },
              ]"
              variant="primary"
            />
            <p class="t-body-sm mode-hint">
              {{
                appMode === 'full'
                  ? 'Full: Spoofs phone model, build props & unique Device ID'
                  : "Device ID: Spoofs only this app's unique Device ID"
              }}
            </p>
          </div>

          <div v-if="appMode === 'full'" class="mode-block">
            <span class="t-label-md field-label">Widevine DRM Level</span>
            <M3Segmented
              v-model="drmLevel"
              :options="[
                { value: '', label: 'Off' },
                { value: 'L1', label: 'L1' },
                { value: 'L3', label: 'L3' },
              ]"
            />
          </div>
        </article>

        <!-- 3. Per-App Android ID (SSAID) -->
        <article class="cfg-card">
          <div class="toggle-row">
            <div class="toggle-copy">
              <span class="t-title-md copy-title">Per-App Android ID (SSAID)</span>
              <span class="t-body-sm copy-sub">
                {{
                  appMode === 'device-id'
                    ? 'Required in Device ID mode — generates an isolated 16-hex Android ID.'
                    : 'Optional: assign a separate 16-hex Android ID for this app (reboot to apply).'
                }}
              </span>
            </div>
            <M3Switch
              size="md"
              :model-value="appMode === 'device-id' ? true : ssaidEnabled"
              :disabled="appMode === 'device-id'"
              aria-label="Enable unique Android ID"
              @update:model-value="onToggleSsaid"
            />
          </div>

          <div v-if="ssaidEnabled || appMode === 'device-id'" class="ssaid-row">
            <input
              v-model="ssaidHex"
              type="text"
              maxlength="16"
              placeholder="16-char hex Android ID"
              aria-label="Random App ID value"
              class="st-input ssaid-input"
            />
            <button
              type="button"
              class="st-pill-btn st-pill-btn--secondary ssaid-btn"
              @click="ssaidHex = generateRandomSsaid()"
            >
              New ID
            </button>
          </div>
          <p
            v-if="(ssaidEnabled || appMode === 'device-id') && ssaidHex && !isValidSsaid(ssaidHex)"
            class="t-body-sm err-note"
          >
            Must be 16 hexadecimal characters (0-9, a-f).
          </p>
        </article>

        <!-- 4. Carrier, SIM & Region Card (Full Mode) -->
        <article v-if="appMode === 'full'" class="cfg-card">
          <header class="card-head">
            <div>
              <h2 class="t-title-md card-title">Carrier, SIM &amp; Region</h2>
              <p class="t-body-sm copy-sub">
                {{
                  hasCarrier
                    ? `${carrier.carrierName || 'Custom'} • ${carrier.country.toUpperCase() || '—'} • ${carrier.timezone || 'Default TZ'}`
                    : 'Optional: spoof operator, country ISO, timezone & locale'
                }}
              </p>
            </div>
            <div class="card-head-actions">
              <button
                v-if="hasCarrier"
                type="button"
                class="st-pill-btn st-pill-btn--error-text clear-carrier-btn"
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
          </header>

          <div v-if="hasCarrier" class="carrier-pills">
            <span v-if="carrier.carrierName" class="carrier-pill t-mono-sm">{{
              carrier.carrierName
            }}</span>
            <span v-if="carrier.plmn" class="carrier-pill t-mono-sm">PLMN {{ carrier.plmn }}</span>
            <span v-if="carrier.locale" class="carrier-pill t-mono-sm">{{ carrier.locale }}</span>
            <span v-if="carrier.timezone" class="carrier-pill t-mono-sm">{{
              carrier.timezone
            }}</span>
          </div>
        </article>

        <!-- 4b. Region, Locale & Pure-Zygisk Binder Shields -->
        <article class="cfg-card">
          <header class="card-head">
            <div>
              <h2 class="t-title-md card-title">Region &amp; Pure-Zygisk Shields</h2>
              <p class="t-body-sm card-sub">
                Enforce Java Locale/TimeZone &amp; intercept Binder IPC without LSPosed
              </p>
            </div>
          </header>

          <div class="fields-grid">
            <div class="field-group">
              <label for="cfg-locale" class="t-label-md field-label">Locale Tag</label>
              <input
                id="cfg-locale"
                v-model="form.locale"
                type="text"
                placeholder="en-US"
                class="st-input"
              />
            </div>
            <div class="field-group">
              <label for="cfg-timezone" class="t-label-md field-label">Timezone ID</label>
              <input
                id="cfg-timezone"
                v-model="form.timezone"
                type="text"
                placeholder="America/New_York"
                class="st-input"
              />
            </div>
          </div>

          <div class="toggle-row adv-switch-row">
            <div class="toggle-copy">
              <span class="t-title-sm copy-title">Hide VPN Transport</span>
              <span class="t-body-sm copy-sub"
                >Strip TRANSPORT_VPN so apps cannot detect active VPN</span
              >
            </div>
            <M3Switch v-model="form.hide_vpn" size="md" />
          </div>

          <div class="toggle-row adv-switch-row">
            <div class="toggle-copy">
              <span class="t-title-sm copy-title">Hide ADB &amp; Dev Mode</span>
              <span class="t-body-sm copy-sub"
                >Return 0 for adb_enabled &amp; development_settings_enabled</span
              >
            </div>
            <M3Switch v-model="form.hide_adb" size="md" />
          </div>

          <div class="toggle-row adv-switch-row">
            <div class="toggle-copy">
              <span class="t-title-sm copy-title">Spoof Play Store Installer</span>
              <span class="t-body-sm copy-sub"
                >Report com.android.vending via PackageManager Binder</span
              >
            </div>
            <M3Switch v-model="spoofInstallerPlay" size="md" />
          </div>

          <div class="toggle-row adv-switch-row">
            <div class="toggle-copy">
              <span class="t-title-sm copy-title">Full Browser &amp; WebView Shield</span>
              <span class="t-body-sm copy-sub"
                >Spoof WebGL/Vulkan GPU, uname(), /proc/cpuinfo, /proc/net &amp; HTTP UA (plus
                VPN/ADB)</span
              >
            </div>
            <M3Switch
              :model-value="form.browser_spoof"
              size="md"
              @update:model-value="onToggleBrowserSpoof"
            />
          </div>

          <div v-if="form.browser_spoof" class="fields-grid">
            <div class="field-group">
              <label for="cfg-gpu-vendor" class="t-label-md field-label">GPU Vendor</label>
              <input
                id="cfg-gpu-vendor"
                v-model="form.gpu_vendor"
                type="text"
                placeholder="Auto (SoC-matched)"
                class="st-input"
              />
            </div>
            <div class="field-group">
              <label for="cfg-gpu-renderer" class="t-label-md field-label">GPU Renderer</label>
              <input
                id="cfg-gpu-renderer"
                v-model="form.gpu_renderer"
                type="text"
                placeholder="Auto (e.g. Adreno 830)"
                class="st-input"
              />
            </div>
          </div>

          <div class="field-group">
            <label class="t-label-md field-label">Live Android ID (No-Reboot Binder Hook)</label>
            <div class="serial-inline">
              <input
                v-model="form.android_id"
                type="text"
                maxlength="32"
                placeholder="16-hex or ${RANDOM_HEX:16}"
                class="st-input t-mono-md"
              />
              <button
                type="button"
                class="st-pill-btn st-pill-btn--secondary serial-gen-btn"
                @click="form.android_id = generateRandomSsaid()"
              >
                New
              </button>
            </div>
          </div>
        </article>

        <!-- 5. Device & Build Properties Card (Full Mode) -->
        <article v-if="appMode === 'full'" class="cfg-card">
          <header class="card-head">
            <h2 class="t-title-md card-title">Device &amp; Build Properties</h2>
            <span class="fields-badge t-label-md">{{ filledFieldCount }} fields</span>
          </header>

          <!-- Inline Prop Safety Warning -->
          <div v-if="safetyReport.findings.length > 0" class="safety-banner">
            <span class="material-symbols-outlined" style="font-size: 18px" aria-hidden="true">
              warning
            </span>
            <span class="t-body-sm">{{ safetyReport.findings[0].message }}</span>
          </div>

          <div class="fields-grid">
            <div class="field-group">
              <label for="cfg-brand" class="t-label-md field-label">Brand</label>
              <input
                id="cfg-brand"
                v-model="form.brand"
                type="text"
                placeholder="google"
                class="st-input"
              />
            </div>

            <div class="field-group">
              <label for="cfg-model" class="t-label-md field-label">Model</label>
              <input
                id="cfg-model"
                v-model="form.model"
                type="text"
                placeholder="Pixel 9 Pro XL"
                class="st-input"
              />
            </div>

            <div class="field-group">
              <label for="cfg-device" class="t-label-md field-label">Device / Codename</label>
              <input
                id="cfg-device"
                v-model="form.device"
                type="text"
                placeholder="komodo"
                class="st-input"
              />
            </div>

            <div class="field-group">
              <label for="cfg-manufacturer" class="t-label-md field-label">Manufacturer</label>
              <input
                id="cfg-manufacturer"
                v-model="form.manufacturer"
                type="text"
                placeholder="Google"
                class="st-input"
              />
            </div>

            <div class="field-group">
              <label for="cfg-board" class="t-label-md field-label">Board / Hardware</label>
              <input
                id="cfg-board"
                v-model="boardHardware"
                type="text"
                placeholder="qcom • pineapple"
                class="st-input"
              />
            </div>

            <div class="field-group">
              <label for="cfg-dpi" class="t-label-md field-label">Density (DPI)</label>
              <input
                id="cfg-dpi"
                v-model="dpiInput"
                type="number"
                inputmode="numeric"
                placeholder="480"
                class="st-input tabular"
              />
            </div>
          </div>

          <div class="field-group">
            <label for="cfg-fingerprint" class="t-label-md field-label">Build Fingerprint</label>
            <textarea
              id="cfg-fingerprint"
              v-model="form.fingerprint"
              rows="2"
              placeholder="brand/product/device:15/BUILD_ID/INC:user/release-keys"
              class="st-textarea"
            />
          </div>

          <!-- Collapsible Advanced & Stealth Options -->
          <button type="button" class="adv-toggle" @click="showAdvanced = !showAdvanced">
            <span class="t-label-md">Advanced Build &amp; Stealth Props</span>
            <span class="material-symbols-outlined" style="font-size: 18px" aria-hidden="true">
              {{ showAdvanced ? 'expand_less' : 'expand_more' }}
            </span>
          </button>

          <div v-if="showAdvanced" class="adv-panel">
            <div class="fields-grid">
              <div class="field-group">
                <label class="t-label-md field-label">Android Version</label>
                <input
                  v-model="form.android_version"
                  type="text"
                  placeholder="15"
                  class="st-input"
                />
              </div>
              <div class="field-group">
                <label class="t-label-md field-label">SDK Int</label>
                <input v-model="sdkInput" type="number" placeholder="35" class="st-input tabular" />
              </div>
              <div class="field-group">
                <label class="t-label-md field-label">Security Patch</label>
                <input
                  v-model="form.security_patch"
                  type="text"
                  placeholder="2025-11-05"
                  class="st-input"
                />
              </div>
              <div class="field-group">
                <label class="t-label-md field-label">SoC Model</label>
                <input v-model="form.soc_model" type="text" placeholder="SM8650" class="st-input" />
              </div>
              <div class="field-group">
                <label class="t-label-md field-label">SoC Platform</label>
                <input
                  v-model="form.soc_platform"
                  type="text"
                  placeholder="pineapple"
                  class="st-input"
                />
              </div>
              <div class="field-group">
                <label class="t-label-md field-label">First API Level</label>
                <input
                  v-model="firstApiInput"
                  type="number"
                  placeholder="34"
                  class="st-input tabular"
                />
              </div>
              <div class="field-group">
                <label class="t-label-md field-label">Serial Number</label>
                <div class="serial-inline">
                  <input
                    v-model="form.serial"
                    type="text"
                    placeholder="Optional serial"
                    class="st-input"
                  />
                  <button
                    type="button"
                    class="st-pill-btn st-pill-btn--secondary serial-gen-btn"
                    @click="form.serial = generateRandomSerial()"
                  >
                    New
                  </button>
                </div>
              </div>
            </div>

            <div class="field-group">
              <label class="t-label-md field-label">Vendor Build Fingerprint</label>
              <textarea
                v-model="form.vendor_fingerprint"
                rows="2"
                placeholder="Optional override for ro.vendor.build.fingerprint"
                class="st-textarea"
              />
            </div>

            <div class="toggle-row adv-switch-row">
              <div class="toggle-copy">
                <span class="t-title-sm copy-title">Force Denylist Unmount</span>
                <span class="t-body-sm copy-sub">Extra mount-namespace hiding for strict apps</span>
              </div>
              <M3Switch v-model="form.force_denylist_unmount" size="md" />
            </div>

            <div class="toggle-row adv-switch-row">
              <div class="toggle-copy">
                <span class="t-title-sm copy-title">Companion Resetprop</span>
                <span class="t-body-sm copy-sub"
                  >Fallback for apps bypassing normal property hooks</span
                >
              </div>
              <M3Switch v-model="form.companion_resetprop" size="md" />
            </div>

            <div class="fields-grid">
              <div class="field-group">
                <label class="t-label-md field-label">RAM (GB)</label>
                <input
                  v-model="ramGbInput"
                  type="number"
                  placeholder="16"
                  class="st-input tabular"
                />
              </div>
              <div class="field-group">
                <label class="t-label-md field-label">Storage (GB)</label>
                <input
                  v-model="storageGbInput"
                  type="number"
                  placeholder="512"
                  class="st-input tabular"
                />
              </div>
              <div class="field-group">
                <label class="t-label-md field-label">Battery (mAh)</label>
                <input
                  v-model="batteryMahInput"
                  type="number"
                  placeholder="5000"
                  class="st-input tabular"
                />
              </div>
              <div class="field-group">
                <label class="t-label-md field-label">Uptime (secs)</label>
                <input
                  v-model="uptimeInput"
                  type="number"
                  placeholder="Auto"
                  class="st-input tabular"
                />
              </div>
            </div>

            <div class="field-group">
              <label class="t-label-md field-label">Wi-Fi MAC Address</label>
              <div class="serial-inline">
                <input
                  v-model="form.wifi_mac"
                  type="text"
                  placeholder="02:xx:xx:xx:xx:xx or ${RANDOM_MAC}"
                  class="st-input t-mono-sm"
                />
                <button
                  type="button"
                  class="st-pill-btn st-pill-btn--secondary serial-gen-btn"
                  @click="form.wifi_mac = generateRandomWifiMac()"
                >
                  New
                </button>
              </div>
            </div>

            <div class="field-group">
              <label class="t-label-md field-label">Kernel Boot ID</label>
              <div class="serial-inline">
                <input
                  v-model="form.boot_id"
                  type="text"
                  placeholder="UUID or ${RANDOM_UUID}"
                  class="st-input t-mono-sm"
                />
                <button
                  type="button"
                  class="st-pill-btn st-pill-btn--secondary serial-gen-btn"
                  @click="form.boot_id = generateRandomBootId()"
                >
                  New
                </button>
              </div>
            </div>

            <div class="field-group">
              <label class="t-label-md field-label">OpenGL ES Version</label>
              <input
                v-model="form.gl_version"
                type="text"
                placeholder="OpenGL ES 3.2 V@0800.0"
                class="st-input t-mono-sm"
              />
            </div>

            <div class="fields-grid">
              <div class="field-group">
                <label class="t-label-md field-label">Vulkan Vendor ID</label>
                <input
                  v-model="form.vulkan_vendor_id"
                  type="text"
                  placeholder="0x5143"
                  class="st-input t-mono-sm"
                />
              </div>
              <div class="field-group">
                <label class="t-label-md field-label">Vulkan Device ID</label>
                <input
                  v-model="form.vulkan_device_id"
                  type="text"
                  placeholder="0x43051000"
                  class="st-input t-mono-sm"
                />
              </div>
            </div>

            <div class="fields-grid">
              <div class="field-group">
                <label class="t-label-md field-label">GPS Latitude</label>
                <input
                  v-model="latInput"
                  type="number"
                  step="any"
                  placeholder="40.7128"
                  class="st-input tabular"
                />
              </div>
              <div class="field-group">
                <label class="t-label-md field-label">GPS Longitude</label>
                <input
                  v-model="lonInput"
                  type="number"
                  step="any"
                  placeholder="-74.0060"
                  class="st-input tabular"
                />
              </div>
            </div>
            <div class="carrier-pills">
              <button
                type="button"
                class="carrier-pill t-label-md"
                @click="setCoords(40.7128, -74.006)"
              >
                New York
              </button>
              <button
                type="button"
                class="carrier-pill t-label-md"
                @click="setCoords(51.5074, -0.1278)"
              >
                London
              </button>
              <button
                type="button"
                class="carrier-pill t-label-md"
                @click="setCoords(35.6762, 139.6503)"
              >
                Tokyo
              </button>
              <button
                type="button"
                class="carrier-pill t-label-md"
                @click="setCoords(1.3521, 103.8198)"
              >
                Singapore
              </button>
              <button
                v-if="latInput || lonInput"
                type="button"
                class="carrier-pill t-label-md"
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

            <div class="field-group">
              <label class="t-label-md field-label">Extra Custom Props (key=value per line)</label>
              <textarea
                v-model="rawCustomProps"
                rows="3"
                placeholder="ro.product.marketname=ROG Phone 8 Pro"
                class="st-textarea"
              />
            </div>
          </div>
        </article>
      </template>
    </main>

    <!-- Native Sticky Bottom Action Bar -->
    <footer class="cfg-footer">
      <button
        type="button"
        class="st-pill-btn st-pill-btn--error-text st-pill-btn--lg"
        :disabled="saving"
        @click="onUseGlobal"
      >
        Use Global
      </button>
      <button
        type="button"
        class="st-pill-btn st-pill-btn--primary st-pill-btn--lg save-btn"
        :disabled="saving"
        @click="onSaveAndApply"
      >
        {{ saving ? 'Saving...' : 'Save & Apply' }}
      </button>
    </footer>

    <DevicePickerSheet
      v-model="devicePickerOpen"
      title="Choose Phone for App"
      @select="onPickDevice"
    />

    <CarrierPickerSheet v-model="carrierPickerOpen" @select="onPickCarrier" />
  </div>
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import M3Switch from '../m3/M3Switch.vue'
import M3Segmented from '../m3/M3Segmented.vue'
import DevicePickerSheet, { type DevicePickResult } from '../m3/DevicePickerSheet.vue'
import CarrierPickerSheet from '../m3/CarrierPickerSheet.vue'
import { useConfigStore } from '../../stores/config'
import { useSsaidStore } from '../../stores/ssaid'
import { useNavigationStore } from '../../stores/navigation'
import type { AppConfig, DeviceInfo, InstalledApp } from '../../types'
import {
  extractCarrierState,
  extractNonCarrierPropsText,
  hasCarrierState,
  mergeCarrierAndRawProps,
  type CarrierState,
} from '../../utils/carrierProps'
import { evaluateDeviceSafety } from '../../utils/propSafety'
import {
  freezeGeneratorTokens,
  generateRandomBootId,
  generateRandomSerial,
  generateRandomSsaid,
  generateRandomWifiMac,
  hasGeneratorTokens,
  isValidSsaid,
} from '../../utils/offlinePresets'
import { relaunchPackage } from '../../utils/hardwareProps'
import { showToast } from '../../utils/toast'

const props = defineProps<{ app: InstalledApp }>()

const configStore = useConfigStore()
const ssaidStore = useSsaidStore()
const navStore = useNavigationStore()

const identitySource = ref<'global' | 'custom'>('global')
const excludeFromGlobal = ref(false)
const appMode = ref<'full' | 'device-id'>('full')
const selectedTemplateName = ref('')
const showAdvanced = ref(false)
const devicePickerOpen = ref(false)
const carrierPickerOpen = ref(false)
const saving = ref(false)
const relaunching = ref(false)

const ssaidEnabled = ref(false)
const ssaidHex = ref('')
const drmLevel = ref('')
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

const boardHardware = ref('')
const dpiInput = ref('')
const sdkInput = ref('')
const ramGbInput = ref('')
const storageGbInput = ref('')
const batteryMahInput = ref('')
const uptimeInput = ref('')
const latInput = ref('')
const lonInput = ref('')
const rawCustomProps = ref('')
const preservedExtras = ref<{
  hide_maps?: string[]
  name?: string
  characteristics?: string
  sdkDelete?: boolean
}>({})

const carrier = reactive<CarrierState>({
  carrierName: '',
  plmn: '',
  country: '',
  timezone: '',
  locale: '',
})

const globalModelSubtitle = computed(() => {
  if (!configStore.isGlobalEnabled) return 'Original Hardware'
  return configStore.getGlobalDeviceSummary() || 'Main Profile'
})

const selectedPhoneLabel = computed(() => {
  if (selectedTemplateName.value) return selectedTemplateName.value
  if (form.marketname) return form.marketname
  if (form.model) return form.model
  return 'Custom Device'
})

const hasCarrier = computed(() => hasCarrierState(carrier))

const filledFieldCount = computed(() => {
  const vals = [
    form.brand,
    form.model,
    form.device,
    form.manufacturer,
    boardHardware.value,
    dpiInput.value,
    form.fingerprint,
    form.android_version,
  ]
  return vals.filter((v) => String(v || '').trim().length > 0).length
})

const safetyReport = computed(() => {
  const preview: DeviceInfo = buildDeviceInfoPayload()
  return evaluateDeviceSafety(preview)
})

function splitBoardHardware(raw: string): { hardware?: string; board?: string } {
  const clean = raw.trim()
  if (!clean) return {}
  if (clean.includes('•')) {
    const [hw, bd] = clean.split('•').map((s) => s.trim())
    return { hardware: hw || undefined, board: bd || undefined }
  }
  return { board: clean, hardware: clean }
}

function applyDeviceInfoToForm(info?: DeviceInfo | null, preserveUserChoices = false) {
  const prevHideVpn = form.hide_vpn
  const prevHideAdb = form.hide_adb
  const prevBrowserSpoof = form.browser_spoof
  const prevGpuVendor = form.gpu_vendor
  const prevGpuRenderer = form.gpu_renderer
  const prevGlVersion = form.gl_version
  const prevVkVendor = form.vulkan_vendor_id
  const prevVkDevice = form.vulkan_device_id
  const prevBootId = form.boot_id
  const prevWifiMac = form.wifi_mac
  const prevAndroidId = form.android_id
  const prevRam = ramGbInput.value
  const prevStorage = storageGbInput.value
  const prevBattery = batteryMahInput.value
  const prevUptime = uptimeInput.value
  const prevLat = latInput.value
  const prevLon = lonInput.value
  const prevInstaller = spoofInstallerPlay.value
  const prevUnmount = form.force_denylist_unmount
  const prevCompanion = form.companion_resetprop
  const prevLocale = form.locale
  const prevTimezone = form.timezone
  const prevCarrier = { ...carrier }
  const prevRawProps = rawCustomProps.value

  form.brand = info?.brand || ''
  form.manufacturer = info?.manufacturer || ''
  form.model = info?.model || ''
  form.device = info?.device || ''
  form.product = info?.product || ''
  form.fingerprint = info?.fingerprint || ''
  form.vendor_fingerprint = info?.vendor_fingerprint || ''
  form.android_version = info?.android_version || ''
  form.security_patch = info?.security_patch || ''
  form.serial = info?.serial || ''
  form.soc_model = info?.soc_model || ''
  form.soc_platform = info?.soc_platform || ''
  drmLevel.value = info?.drm_security_level ? String(info.drm_security_level) : ''
  firstApiInput.value = info?.first_api_level ? String(info.first_api_level) : ''
  form.build_id = info?.build_id || ''
  form.display_id = info?.display_id || ''
  form.incremental = info?.incremental || ''
  form.marketname = info?.marketname || ''

  form.force_denylist_unmount =
    info?.force_denylist_unmount !== undefined
      ? Boolean(info.force_denylist_unmount)
      : preserveUserChoices
        ? prevUnmount
        : false
  form.companion_resetprop =
    info?.companion_resetprop !== undefined
      ? Boolean(info.companion_resetprop)
      : preserveUserChoices
        ? prevCompanion
        : false
  form.hide_vpn =
    info?.hide_vpn !== undefined
      ? Boolean(info.hide_vpn)
      : preserveUserChoices
        ? prevHideVpn
        : false
  form.hide_adb =
    info?.hide_adb !== undefined
      ? Boolean(info.hide_adb)
      : preserveUserChoices
        ? prevHideAdb
        : false
  form.browser_spoof =
    info?.browser_spoof !== undefined
      ? Boolean(info.browser_spoof)
      : preserveUserChoices
        ? prevBrowserSpoof
        : false
  form.gpu_vendor = info?.gpu_vendor || (preserveUserChoices ? prevGpuVendor : '')
  form.gpu_renderer = info?.gpu_renderer || (preserveUserChoices ? prevGpuRenderer : '')
  form.gl_version = info?.gl_version || (preserveUserChoices ? prevGlVersion : '')
  form.vulkan_vendor_id = info?.vulkan_vendor_id || (preserveUserChoices ? prevVkVendor : '')
  form.vulkan_device_id = info?.vulkan_device_id || (preserveUserChoices ? prevVkDevice : '')
  form.boot_id = info?.boot_id || (preserveUserChoices ? prevBootId : '')
  form.wifi_mac = info?.wifi_mac || (preserveUserChoices ? prevWifiMac : '')
  form.android_id = info?.android_id || (preserveUserChoices ? prevAndroidId : '')
  ramGbInput.value = info?.ram_gb ? String(info.ram_gb) : preserveUserChoices ? prevRam : ''
  storageGbInput.value = info?.storage_gb
    ? String(info.storage_gb)
    : preserveUserChoices
      ? prevStorage
      : ''
  batteryMahInput.value = info?.battery_mah
    ? String(info.battery_mah)
    : preserveUserChoices
      ? prevBattery
      : ''
  uptimeInput.value =
    info?.uptime_secs !== undefined
      ? String(info.uptime_secs)
      : preserveUserChoices
        ? prevUptime
        : ''
  latInput.value =
    info?.location_lat !== undefined
      ? String(info.location_lat)
      : preserveUserChoices
        ? prevLat
        : ''
  lonInput.value =
    info?.location_lon !== undefined
      ? String(info.location_lon)
      : preserveUserChoices
        ? prevLon
        : ''
  spoofInstallerPlay.value =
    info?.spoof_installer !== undefined
      ? info.spoof_installer === 'com.android.vending'
      : preserveUserChoices
        ? prevInstaller
        : false

  const c0 = extractCarrierState(info?.custom_props)
  form.locale = info?.locale || c0.locale || (preserveUserChoices ? prevLocale : '')
  form.timezone = info?.timezone || c0.timezone || (preserveUserChoices ? prevTimezone : '')

  const hwParts = [info?.hardware, info?.board].filter(Boolean)
  boardHardware.value =
    hwParts.length === 2 && hwParts[0] !== hwParts[1]
      ? `${hwParts[0]} • ${hwParts[1]}`
      : hwParts[0] || ''

  dpiInput.value = info?.dpi ? String(info.dpi) : ''
  sdkInput.value = typeof info?.sdk_int === 'number' ? String(info.sdk_int) : ''

  const c = extractCarrierState(info?.custom_props)
  const usePrevCarrier = preserveUserChoices && !hasCarrierState(c)
  carrier.carrierName = usePrevCarrier ? prevCarrier.carrierName : c.carrierName
  carrier.plmn = usePrevCarrier ? prevCarrier.plmn : c.plmn
  carrier.country = usePrevCarrier ? prevCarrier.country : c.country
  carrier.timezone = usePrevCarrier ? prevCarrier.timezone : c.timezone
  carrier.locale = usePrevCarrier ? prevCarrier.locale : c.locale
  const nextRaw = extractNonCarrierPropsText(info?.custom_props)
  rawCustomProps.value = nextRaw || (preserveUserChoices ? prevRawProps : '')
  preservedExtras.value = {
    hide_maps: info?.hide_maps
      ? [...info.hide_maps]
      : preserveUserChoices
        ? preservedExtras.value.hide_maps
        : undefined,
    name: info?.name,
    characteristics: info?.characteristics,
    sdkDelete: info?.sdk_int === '__DELETE__',
  }
}

function hydrateFromStore(pkg: string) {
  const tplName = configStore.getAppTemplate(pkg)
  const direct = configStore.getAppConfig(pkg)
  const ssaidEntry = ssaidStore.targets.find((t) => t.package === pkg)

  excludeFromGlobal.value = configStore.isPackageExcludedFromGlobal(pkg)
  ssaidEnabled.value = Boolean(ssaidEntry)
  ssaidHex.value = ssaidEntry?.ssaid || generateRandomSsaid()

  if (tplName) {
    identitySource.value = 'custom'
    appMode.value = 'full'
    selectedTemplateName.value = tplName
    applyDeviceInfoToForm(configStore.getTemplate(tplName))
  } else if (direct) {
    identitySource.value = 'custom'
    appMode.value = 'full'
    selectedTemplateName.value = direct.marketname || direct.model || 'Custom Device'
    applyDeviceInfoToForm(direct)
  } else if (ssaidEntry) {
    identitySource.value = 'custom'
    appMode.value = 'device-id'
    selectedTemplateName.value = 'Device ID Only'
    applyDeviceInfoToForm(null)
  } else {
    identitySource.value = 'global'
    appMode.value = 'full'
    selectedTemplateName.value = ''
    applyDeviceInfoToForm(null)
  }
}

watch(
  () => props.app.packageName,
  (pkg) => {
    hydrateFromStore(pkg)
  },
  { immediate: true }
)

const hasAnyRandomTokens = computed(() =>
  [form.serial, form.android_id, form.boot_id, form.wifi_mac, rawCustomProps.value].some((v) =>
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
  if (rawCustomProps.value) rawCustomProps.value = freezeGeneratorTokens(rawCustomProps.value)
  showToast('Random tokens frozen into fixed IDs', 'success')
}

function onToggleSsaid(next: boolean) {
  ssaidEnabled.value = next
  if (next && !isValidSsaid(ssaidHex.value)) {
    ssaidHex.value = generateRandomSsaid()
  }
}

function onToggleBrowserSpoof(next: boolean) {
  form.browser_spoof = next
  if (next && (!form.hide_vpn || !form.hide_adb)) {
    form.hide_vpn = true
    form.hide_adb = true
    showToast('Browser Shield enabled (VPN & ADB also hidden)', 'success')
  }
}

function onPickDevice(result: DevicePickResult) {
  selectedTemplateName.value = result.name
  applyDeviceInfoToForm(result.template, true)
  identitySource.value = 'custom'
  appMode.value = 'full'
  showToast(`Loaded ${result.name}`)
}

function onPickCarrier(next: CarrierState) {
  carrier.carrierName = next.carrierName
  carrier.plmn = next.plmn
  carrier.country = next.country
  carrier.timezone = next.timezone
  carrier.locale = next.locale
  if (next.locale) form.locale = next.locale
  if (next.timezone) form.timezone = next.timezone
  showToast(`Applied ${next.carrierName}`)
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

function buildDeviceInfoPayload(): DeviceInfo {
  const { hardware, board } = splitBoardHardware(boardHardware.value)
  const dpiNum = parseInt(String(dpiInput.value || '').trim(), 10)
  const sdkNum = parseInt(String(sdkInput.value || '').trim(), 10)
  const firstApiNum = parseInt(String(firstApiInput.value || '').trim(), 10)
  carrier.locale = form.locale.trim()
  carrier.timezone = form.timezone.trim()
  const customProps = mergeCarrierAndRawProps(carrier, rawCustomProps.value)

  const info: DeviceInfo = {}
  if (form.brand.trim()) info.brand = form.brand.trim()
  if (form.manufacturer.trim()) info.manufacturer = form.manufacturer.trim()
  if (form.model.trim()) info.model = form.model.trim()
  if (form.device.trim()) info.device = form.device.trim()
  if (form.product.trim()) info.product = form.product.trim()
  if (preservedExtras.value.name) info.name = preservedExtras.value.name
  if (preservedExtras.value.characteristics) {
    info.characteristics = preservedExtras.value.characteristics
  }
  if (hardware) info.hardware = hardware
  if (board) info.board = board
  if (form.fingerprint.trim()) info.fingerprint = form.fingerprint.trim()
  if (form.vendor_fingerprint.trim()) info.vendor_fingerprint = form.vendor_fingerprint.trim()
  if (form.android_version.trim()) info.android_version = form.android_version.trim()
  if (form.security_patch.trim()) info.security_patch = form.security_patch.trim()
  if (form.serial.trim()) info.serial = form.serial.trim()
  if (form.soc_model.trim()) info.soc_model = form.soc_model.trim()
  if (form.soc_platform.trim()) info.soc_platform = form.soc_platform.trim()
  if (drmLevel.value === 'L1' || drmLevel.value === 'L3') {
    info.drm_security_level = drmLevel.value
  }
  if (!Number.isNaN(firstApiNum) && firstApiNum > 0) info.first_api_level = firstApiNum
  if (form.build_id.trim()) info.build_id = form.build_id.trim()
  if (form.display_id.trim()) info.display_id = form.display_id.trim()
  if (form.incremental.trim()) info.incremental = form.incremental.trim()
  if (form.marketname.trim()) info.marketname = form.marketname.trim()
  if (!Number.isNaN(dpiNum) && dpiNum > 0) info.dpi = dpiNum
  if (!Number.isNaN(sdkNum) && sdkNum > 0) {
    info.sdk_int = sdkNum
  } else if (preservedExtras.value.sdkDelete && !String(sdkInput.value || '').trim()) {
    info.sdk_int = '__DELETE__'
  }
  if (form.locale.trim()) info.locale = form.locale.trim()
  if (form.timezone.trim()) info.timezone = form.timezone.trim()
  if (form.hide_vpn) info.hide_vpn = true
  if (form.hide_adb) info.hide_adb = true
  if (form.browser_spoof) info.browser_spoof = true
  if (form.gpu_vendor.trim()) info.gpu_vendor = form.gpu_vendor.trim()
  if (form.gpu_renderer.trim()) info.gpu_renderer = form.gpu_renderer.trim()
  if (form.gl_version.trim()) info.gl_version = form.gl_version.trim()
  if (form.vulkan_vendor_id.trim()) info.vulkan_vendor_id = form.vulkan_vendor_id.trim()
  if (form.vulkan_device_id.trim()) info.vulkan_device_id = form.vulkan_device_id.trim()
  if (form.boot_id.trim()) info.boot_id = form.boot_id.trim()
  if (form.wifi_mac.trim()) info.wifi_mac = form.wifi_mac.trim()
  if (form.android_id.trim()) info.android_id = form.android_id.trim()
  const ramNum = parseInt(String(ramGbInput.value || '').trim(), 10)
  const storageNum = parseInt(String(storageGbInput.value || '').trim(), 10)
  const batteryNum = parseInt(String(batteryMahInput.value || '').trim(), 10)
  const uptimeNum = parseInt(String(uptimeInput.value || '').trim(), 10)
  const latNum = parseFloat(String(latInput.value || '').trim())
  const lonNum = parseFloat(String(lonInput.value || '').trim())
  if (!Number.isNaN(ramNum) && ramNum > 0) info.ram_gb = ramNum
  if (!Number.isNaN(storageNum) && storageNum > 0) info.storage_gb = storageNum
  if (!Number.isNaN(batteryNum) && batteryNum >= 500) info.battery_mah = batteryNum
  if (!Number.isNaN(uptimeNum) && uptimeNum >= 0) info.uptime_secs = uptimeNum
  if (Number.isFinite(latNum) && latNum >= -90 && latNum <= 90) info.location_lat = latNum
  if (Number.isFinite(lonNum) && lonNum >= -180 && lonNum <= 180) info.location_lon = lonNum
  if (spoofInstallerPlay.value) info.spoof_installer = 'com.android.vending'
  if (form.force_denylist_unmount) info.force_denylist_unmount = true
  if (form.companion_resetprop) info.companion_resetprop = true
  if (preservedExtras.value.hide_maps && preservedExtras.value.hide_maps.length > 0) {
    info.hide_maps = [...preservedExtras.value.hide_maps]
  }
  if (customProps) info.custom_props = customProps
  return info
}

async function onUseGlobal() {
  saving.value = true
  try {
    const pkg = props.app.packageName
    await configStore.clearAppConfig(pkg)
    await configStore.setPackageGlobalExclusion(pkg, false)
    if (ssaidStore.targets.some((t) => t.package === pkg)) {
      await ssaidStore.removeTarget(pkg)
    }
    showToast(`${props.app.appName} now uses Main Profile`, 'success')
    navStore.closeAppConfig()
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to reset app', 'error')
  } finally {
    saving.value = false
  }
}

async function onSaveAndApply() {
  const pkg = props.app.packageName
  const wantSsaid =
    identitySource.value === 'custom' && (appMode.value === 'device-id' || ssaidEnabled.value)

  if (wantSsaid && !isValidSsaid(ssaidHex.value)) {
    showToast('Android ID must be 16 hex characters', 'error')
    return
  }
  if (
    form.android_id.trim() &&
    !hasGeneratorTokens(form.android_id.trim()) &&
    !isValidSsaid(form.android_id.trim())
  ) {
    showToast('Live Android ID must be 16 hex characters', 'error')
    return
  }

  saving.value = true
  try {
    if (identitySource.value === 'global') {
      await configStore.clearAppConfig(pkg)
      await configStore.setPackageGlobalExclusion(pkg, excludeFromGlobal.value)
      if (ssaidStore.targets.some((t) => t.package === pkg)) {
        await ssaidStore.removeTarget(pkg)
      }
      showToast(
        excludeFromGlobal.value
          ? `${props.app.appName} excluded from Global`
          : `${props.app.appName} set to Main Profile`,
        'success'
      )
      navStore.closeAppConfig()
      return
    }

    // Custom mode
    await configStore.setPackageGlobalExclusion(pkg, false)

    if (appMode.value === 'device-id') {
      await configStore.clearAppConfig(pkg)
      await ssaidStore.setTarget(pkg, ssaidHex.value.trim().toLowerCase())
      showToast('Device ID saved (reboot to apply SSAID)', 'success')
      navStore.closeAppConfig()
      return
    }

    // Full mode: save direct AppConfig with all edited fields
    const payload: AppConfig = {
      package: pkg,
      ...buildDeviceInfoPayload(),
    }
    if (!payload.model && !payload.brand && !payload.fingerprint) {
      showToast('Select a phone or enter at least Model / Brand', 'error')
      return
    }

    // Atomically move from any template/exclusion to direct AppConfig
    await configStore.setAppConfig(payload)

    if (ssaidEnabled.value) {
      await ssaidStore.setTarget(pkg, ssaidHex.value.trim().toLowerCase())
    } else if (ssaidStore.targets.some((t) => t.package === pkg)) {
      await ssaidStore.removeTarget(pkg)
    }

    showToast(`Saved spoofing config for ${props.app.appName}`, 'success')
    navStore.closeAppConfig()
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to save config', 'error')
  } finally {
    saving.value = false
  }
}

async function onRelaunch() {
  relaunching.value = true
  try {
    await relaunchPackage(props.app.packageName)
    showToast(`Relaunched ${props.app.appName}`, 'success')
  } catch {
    showToast('Could not relaunch app', 'error')
  } finally {
    relaunching.value = false
  }
}
</script>

<style scoped>
.cfg-page {
  width: 100%;
  max-width: 640px;
  min-height: 100dvh;
  margin: 0 auto;
  display: flex;
  flex-direction: column;
  padding-bottom: calc(88px + var(--safe-bottom));
}

.cfg-header {
  position: sticky;
  top: 0;
  z-index: 20;
  background: var(--md-surface-glass);
  backdrop-filter: blur(18px);
  -webkit-backdrop-filter: blur(18px);
  padding: calc(14px + var(--safe-top)) 16px 12px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.cfg-header-left {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
  flex: 1;
}

.cfg-header-titles {
  min-width: 0;
  flex: 1;
}

.cfg-title {
  margin: 0;
  color: var(--md-on-surface);
}

.cfg-pkg {
  margin: 0;
  color: var(--md-on-surface-variant);
}

.relaunch-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 40px;
  padding: 8px 15px;
  border-radius: var(--md-shape-full);
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
  flex-shrink: 0;
  transition:
    transform var(--dur-state) var(--ease-state),
    opacity var(--dur-state) var(--ease-state);
}

.relaunch-btn:active {
  transform: scale(0.96);
}

.cfg-main {
  flex: 1;
  padding: 6px 16px 20px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.cfg-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.cfg-kicker {
  color: var(--md-primary);
  padding: 0 6px;
}

.src-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.src-card {
  border-radius: var(--md-shape-md);
  background: var(--md-surface-container-low);
  padding: 13px 14px;
  display: flex;
  align-items: center;
  gap: 10px;
  text-align: left;
  border: 1.5px solid var(--md-outline-subtle);
  transition:
    background var(--dur-spring) var(--ease-spring),
    border-color var(--dur-state) var(--ease-state),
    transform var(--dur-state) var(--ease-state);
}

.src-card:active {
  transform: scale(0.97);
}

.src-card.is-selected {
  background: var(--md-primary-container);
  border-color: transparent;
}

.src-ico {
  color: var(--md-on-surface-variant);
  flex-shrink: 0;
}

.src-card.is-selected .src-ico {
  color: var(--md-on-primary-container);
}

.src-text {
  min-width: 0;
  flex: 1;
}

.src-title {
  color: var(--md-on-surface);
}

.src-sub {
  color: var(--md-on-surface-variant);
}

.src-card.is-selected .src-title,
.src-card.is-selected .src-sub {
  color: var(--md-on-primary-container);
}

.cfg-card {
  border-radius: var(--md-shape-lg);
  background: var(--md-surface-container-low);
  border: 1px solid var(--md-outline-subtle);
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.bypass-card {
  margin-top: 4px;
}

.selected-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.selected-left {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
  flex: 1;
}

.selected-icon {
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

.selected-titles {
  min-width: 0;
  flex: 1;
}

.selected-kicker {
  display: block;
  color: var(--md-primary);
}

.selected-name {
  margin: 0;
  color: var(--md-on-surface);
}

.mode-block {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.mode-hint {
  margin: 0;
  padding: 0 4px;
  color: var(--md-on-surface-variant);
}

.toggle-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.toggle-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.copy-title {
  color: var(--md-on-surface);
}

.copy-sub {
  margin: 0;
  color: var(--md-on-surface-variant);
}

.serial-inline {
  display: flex;
  align-items: center;
  gap: 6px;
}

.serial-inline .st-input {
  flex: 1;
  min-width: 0;
}

.serial-gen-btn {
  padding: 8px 12px;
  flex-shrink: 0;
}

.ssaid-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.ssaid-input {
  flex: 1;
  min-width: 0;
}

.ssaid-btn {
  padding: 10px 16px;
}

.err-note {
  margin: 0;
  color: var(--md-error);
}

.card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.card-title {
  margin: 0;
  color: var(--md-on-surface);
}

.card-sub {
  margin: 2px 0 0;
  color: var(--md-on-surface-variant);
}

.card-head-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.clear-carrier-btn {
  padding: 6px 10px;
}

.carrier-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.carrier-pill {
  padding: 6px 12px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  color: var(--md-on-surface);
}

.fields-badge {
  padding: 3px 10px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  color: var(--md-primary);
  flex-shrink: 0;
}

.safety-banner {
  border-radius: 14px;
  background: var(--md-warning-container);
  color: var(--md-on-warning-container);
  padding: 11px 14px;
  display: flex;
  align-items: flex-start;
  gap: 8px;
}

.fields-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.field-group {
  display: flex;
  flex-direction: column;
  gap: 5px;
  min-width: 0;
}

.field-label {
  color: var(--md-on-surface-variant);
}

.adv-toggle {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 44px;
  padding: 10px 4px 2px;
  border-top: 1px solid var(--md-outline-subtle);
  color: var(--md-primary);
}

.adv-panel {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding-top: 4px;
}

.adv-switch-row {
  padding: 4px 0;
}

.cfg-footer {
  position: fixed;
  bottom: 0;
  left: 50%;
  transform: translateX(-50%);
  z-index: 30;
  width: 100%;
  max-width: 640px;
  background: var(--md-nav-glass);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  border-top: 1px solid var(--md-outline-subtle);
  padding: 12px 16px calc(12px + var(--safe-bottom));
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.save-btn {
  flex: 1;
}
</style>
