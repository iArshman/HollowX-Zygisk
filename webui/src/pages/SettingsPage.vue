<template>
  <TopAppBar title="Settings" subtitle="Theme, stealth protection &amp; backup" hide-reboot />

  <main class="st-main m3-stagger">
    <!-- 1. Expressive Appearance Studio (4-Axis M3E Engine) -->
    <section class="m3-section" aria-labelledby="sec-appearance">
      <div class="m3-section-header">
        <span id="sec-appearance" class="t-label-sm m3-section-kicker">
          Expressive Appearance
        </span>
      </div>

      <div class="m3-group">
        <!-- Theme Mode -->
        <div class="m3-group-item set-block-row">
          <span class="t-title-sm set-title">Theme</span>
          <M3Segmented
            :model-value="settingsStore.theme"
            :options="[
              { value: 'dark', label: 'Dark', icon: 'dark_mode' },
              { value: 'light', label: 'Light', icon: 'light_mode' },
              { value: 'system', label: 'Auto', icon: 'contrast' },
            ]"
            @update:model-value="onThemeChange"
          />
        </div>

        <!-- Seed Palette + Custom Color Picker -->
        <div class="m3-group-item set-block-row">
          <div class="set-row-inline">
            <div class="set-copy">
              <span class="t-title-sm set-title">Color Palette</span>
              <span class="t-body-sm set-sub">Dynamic tonal scheme from seed</span>
            </div>
            <span class="t-mono-sm seed-hex-pill">{{ activeSeedLabel }}</span>
          </div>

          <div class="seed-row" role="radiogroup" aria-label="Accent color palette">
            <button
              v-for="seed in ACCENT_SEEDS"
              :key="seed.id"
              type="button"
              role="radio"
              :aria-checked="settingsStore.accentSeed === seed.id"
              class="seed-dot"
              :class="{ 'is-selected': settingsStore.accentSeed === seed.id }"
              :style="{ background: seed.swatch, color: onColorFor(seed.swatch) }"
              :aria-label="seed.label"
              :title="seed.label"
              @click="settingsStore.setAccentSeed(seed.id)"
            >
              <span
                v-if="settingsStore.accentSeed === seed.id"
                class="material-symbols-outlined seed-check"
                style="font-size: 18px"
                aria-hidden="true"
              >
                check
              </span>
            </button>

            <!-- Custom Seed Hex Picker -->
            <label
              class="seed-dot seed-dot--custom"
              :class="{ 'is-selected': settingsStore.accentSeed === 'custom' }"
              :style="{
                background: settingsStore.customSeedHex,
                color: onColorFor(settingsStore.customSeedHex),
              }"
              title="Pick custom seed color"
            >
              <input
                type="color"
                class="seed-color-input"
                aria-label="Custom seed color"
                :value="settingsStore.customSeedHex"
                @input="onCustomSeedInput"
              />
              <span
                v-if="settingsStore.accentSeed === 'custom'"
                class="material-symbols-outlined seed-check"
                style="font-size: 18px"
                aria-hidden="true"
              >
                check
              </span>
              <svg
                v-else
                viewBox="0 0 24 24"
                width="18"
                height="18"
                class="seed-check"
                aria-hidden="true"
              >
                <path
                  fill="currentColor"
                  d="M12 22C6.49 22 2 17.51 2 12S6.49 2 12 2s10 4.04 10 9c0 3.31-2.69 6-6 6h-1.77c-.28 0-.5.22-.5.5 0 .12.05.23.13.33.41.47.64 1.06.64 1.67A2.5 2.5 0 0 1 12 22zm0-18c-4.41 0-8 3.59-8 8s3.59 8 8 8c.28 0 .5-.22.5-.5a.54.54 0 0 0-.14-.35c-.41-.46-.63-1.05-.63-1.65a2.5 2.5 0 0 1 2.5-2.5H16c2.21 0 4-1.79 4-4 0-3.86-3.59-7-8-7zM6.5 13a1.5 1.5 0 1 1 0-3 1.5 1.5 0 0 1 0 3zm3-4a1.5 1.5 0 1 1 0-3 1.5 1.5 0 0 1 0 3zm5 0a1.5 1.5 0 1 1 0-3 1.5 1.5 0 0 1 0 3zm3 4a1.5 1.5 0 1 1 0-3 1.5 1.5 0 0 1 0 3z"
                />
              </svg>
            </label>
          </div>
        </div>

        <!-- Contrast Axis -->
        <div class="m3-group-item set-block-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Contrast</span>
            <span class="t-body-sm set-sub">Adjust tonal separation for readability</span>
          </div>
          <M3Segmented
            :model-value="settingsStore.contrast"
            :options="[
              { value: 'standard', label: 'Standard' },
              { value: 'medium', label: 'Medium' },
              { value: 'high', label: 'High' },
            ]"
            @update:model-value="onContrastChange"
          />
        </div>

        <!-- Shape Scale Axis -->
        <div class="m3-group-item set-block-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Shape Scale</span>
            <span class="t-body-sm set-sub">Corner geometry across cards, sheets &amp; chips</span>
          </div>
          <M3Segmented
            :model-value="settingsStore.shapeScale"
            :options="[
              {
                value: 'square',
                label: 'Square',
                svgPath:
                  'M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zm0 2v14h14V5H5z',
              },
              {
                value: 'rounded',
                label: 'Rounded',
                svgPath:
                  'M7 3h10a4 4 0 0 1 4 4v10a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4V7a4 4 0 0 1 4-4zm0 2a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2H7z',
              },
              {
                value: 'full',
                label: 'Full',
                svgPath:
                  'M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 2a8 8 0 1 1 0 16 8 8 0 0 1 0-16z',
              },
            ]"
            @update:model-value="onShapeScaleChange"
          />
        </div>

        <!-- Typography Axis -->
        <div class="m3-group-item set-block-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Typography</span>
            <span class="t-body-sm set-sub">Variable &amp; editorial typefaces</span>
          </div>
          <div class="font-grid" role="radiogroup" aria-label="Font family">
            <button
              v-for="opt in FONT_OPTIONS"
              :key="opt.key"
              type="button"
              role="radio"
              :aria-checked="settingsStore.fontKey === opt.key"
              class="font-card"
              :class="{ 'is-selected': settingsStore.fontKey === opt.key }"
              @click="settingsStore.setFontKey(opt.key)"
            >
              <span class="font-sample" :style="{ fontFamily: opt.displayFamily }">Aa</span>
              <span class="font-meta">
                <span class="t-title-sm font-name">{{ opt.label }}</span>
                <span class="t-body-sm font-desc truncate">{{ opt.preview }}</span>
              </span>
            </button>
          </div>
        </div>

        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Emphasized Headlines</span>
            <span class="t-body-sm set-sub">Bolder expressive display &amp; title weights</span>
          </div>
          <M3Switch
            size="md"
            aria-label="Emphasized Headlines"
            :model-value="settingsStore.emphasizedType"
            @update:model-value="settingsStore.setEmphasizedType($event)"
          />
        </div>

        <!-- Motion Physics Axis -->
        <div class="m3-group-item set-block-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Motion Physics</span>
            <span class="t-body-sm set-sub">Playful spring overshoot or crisp linear motion</span>
          </div>
          <M3Segmented
            :model-value="settingsStore.motionScheme"
            :options="[
              {
                value: 'expressive',
                label: 'Expressive',
                svgPath:
                  'M19 9l1.25-2.75L23 5l-2.75-1.25L19 1l-1.25 2.75L15 5l2.75 1.25L19 9zm-7.5.5L9 4 6.5 9.5 1 12l5.5 2.5L9 20l2.5-5.5L17 12l-5.5-2.5zM19 15l-1.25 2.75L15 19l2.75 1.25L19 23l1.25-2.75L23 19l-2.75-1.25L19 15z',
              },
              {
                value: 'standard',
                label: 'Standard',
                svgPath: 'M13 3L4 14h7v7l9-11h-7V3z',
              },
            ]"
            @update:model-value="onMotionChange"
          />
        </div>
      </div>
    </section>

    <!-- 2. System Stealth -->
    <section class="m3-section" aria-labelledby="sec-stealth">
      <div class="m3-section-header">
        <span id="sec-stealth" class="t-label-sm m3-section-kicker">System Stealth</span>
      </div>

      <div class="set-callout t-body-sm">
        <span class="material-symbols-outlined" style="font-size: 18px" aria-hidden="true">
          info
        </span>
        <span>
          Extra system-wide hiding applied on startup and automatically restored when turned off.
          Leave off if another hiding module already handles these.
        </span>
      </div>

      <div class="m3-group">
        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Hide Unlocked Bootloader</span>
            <span class="t-body-sm set-sub">
              Makes banking and security apps see a locked, verified phone.
            </span>
          </div>
          <M3Switch
            size="md"
            aria-label="Hide Unlocked Bootloader"
            :model-value="Boolean(configStore.config.stealth_boot_state)"
            @update:model-value="onToggleStealth('stealth_boot_state', $event)"
          />
        </div>

        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Normal Security Status</span>
            <span class="t-body-sm set-sub">
              Hides modified system security and startup flags from strict apps.
            </span>
          </div>
          <M3Switch
            size="md"
            aria-label="Normal Security Status"
            :model-value="Boolean(configStore.config.stealth_selinux)"
            @update:model-value="onToggleStealth('stealth_selinux', $event)"
          />
        </div>

        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Hide USB Debugging</span>
            <span class="t-body-sm set-sub">
              Hides PC debugging status from apps. Turn off when connecting to a computer.
            </span>
          </div>
          <M3Switch
            size="md"
            aria-label="Hide USB Debugging"
            :model-value="Boolean(configStore.config.stealth_adb_usb)"
            @update:model-value="onToggleStealth('stealth_adb_usb', $event)"
          />
        </div>

        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Hide Custom ROM &amp; Emulator Traces</span>
            <span class="t-body-sm set-sub">
              Removes custom ROM and emulator clues so your phone looks like stock software.
            </span>
          </div>
          <M3Switch
            size="md"
            aria-label="Hide Custom ROM and Emulator Traces"
            :model-value="Boolean(configStore.config.stealth_anti_emulator)"
            @update:model-value="onToggleStealth('stealth_anti_emulator', $event)"
          />
        </div>
      </div>
    </section>

    <!-- 3. Safety & Recovery -->
    <section class="m3-section" aria-labelledby="sec-safety">
      <div class="m3-section-header">
        <span id="sec-safety" class="t-label-sm m3-section-kicker">Safety &amp; Recovery</span>
      </div>

      <div class="m3-group">
        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Auto-Recovery Protection</span>
            <span class="t-body-sm set-sub">
              Automatically pauses HollowX if your phone fails to start twice
            </span>
          </div>
          <M3Switch
            size="md"
            aria-label="Auto-Recovery Protection"
            :model-value="ssaidStore.bootGuardEnabled"
            @update:model-value="onToggleBootGuard"
          />
        </div>

        <button
          type="button"
          class="m3-group-item set-action-row"
          @click="navStore.requestHealthSheet()"
        >
          <div class="set-copy">
            <span class="t-title-sm set-title">Protection Status &amp; Activity Logs</span>
            <span class="t-body-sm set-sub">Check profile notices and recent activity</span>
          </div>
          <span
            class="material-symbols-outlined set-chev"
            style="font-size: 20px"
            aria-hidden="true"
          >
            chevron_right
          </span>
        </button>

        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Restore Original App IDs</span>
            <span class="t-body-sm set-sub">
              Reset all Private App IDs back to your phone defaults
            </span>
          </div>
          <button
            type="button"
            class="st-pill-btn st-pill-btn--error"
            :disabled="restoringSsaid"
            @click="onRestoreSsaid"
          >
            {{ restoringSsaid ? 'Restoring...' : 'Restore' }}
          </button>
        </div>

        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Reset All Settings</span>
            <span class="t-body-sm set-sub">Clear saved profiles and app customizations</span>
          </div>
          <button
            type="button"
            class="st-pill-btn st-pill-btn--error"
            @click="resetConfirmOpen = true"
          >
            Reset
          </button>
        </div>
      </div>
    </section>

    <!-- 4. Backup & Import -->
    <section class="m3-section" aria-labelledby="sec-backup">
      <div class="m3-section-header">
        <span id="sec-backup" class="t-label-sm m3-section-kicker">Backup &amp; Import</span>
      </div>

      <div class="m3-group">
        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Backup &amp; Restore</span>
            <span class="t-body-sm set-sub">
              Save or restore your profiles, app settings, and Private IDs
            </span>
          </div>
          <div class="m3-connected-group backup-actions">
            <button
              type="button"
              class="m3-conn-btn st-pill-btn st-pill-btn--surface"
              @click="exportFullBackup"
            >
              Export
            </button>
            <button
              type="button"
              class="m3-conn-btn st-pill-btn st-pill-btn--tonal"
              @click="triggerBackupImport"
            >
              Restore
            </button>
            <input
              ref="backupInput"
              type="file"
              accept=".json"
              class="sr-hidden"
              @change="onRestoreBackupFile"
            />
          </div>
        </div>

        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Import from Firmware File</span>
            <span class="t-body-sm set-sub">
              Create a phone profile from a build.prop or ROM ZIP file
            </span>
          </div>
          <button type="button" class="st-pill-btn st-pill-btn--tonal" @click="triggerConvertFile">
            Import
          </button>
          <input
            ref="convertInput"
            type="file"
            accept=".prop,.txt,.zip"
            class="sr-hidden"
            @change="onConvertFile"
          />
        </div>

        <!-- Collapsible Advanced Options -->
        <button
          type="button"
          class="m3-group-item set-action-row"
          :aria-expanded="showAdvanced"
          @click="showAdvanced = !showAdvanced"
        >
          <div class="set-copy">
            <span class="t-title-sm set-title">Advanced Options</span>
            <span class="t-body-sm set-sub">Extra root isolation and diagnostic logging</span>
          </div>
          <span
            class="material-symbols-outlined set-chev"
            :class="{ 'is-open': showAdvanced }"
            style="font-size: 20px"
            aria-hidden="true"
          >
            expand_more
          </span>
        </button>

        <Transition name="m3-expand">
          <div v-if="showAdvanced" class="adv-sub-group">
            <div class="m3-group-item set-row">
              <div class="set-copy">
                <span class="t-title-sm set-title">Extra Root Isolation by Default</span>
                <span class="t-body-sm set-sub">
                  Apply stronger hiding automatically for all customized apps
                </span>
              </div>
              <M3Switch
                size="md"
                aria-label="Extra Root Isolation by Default"
                :model-value="Boolean(configStore.config.default_force_denylist_unmount)"
                @update:model-value="onToggleDefaultUnmount"
              />
            </div>

            <div class="m3-group-item set-row">
              <div class="set-copy">
                <span class="t-title-sm set-title">Diagnostic Logging</span>
                <span class="t-body-sm set-sub"
                  >Save detailed troubleshooting logs for support</span
                >
              </div>
              <M3Switch
                size="md"
                aria-label="Diagnostic Logging"
                :model-value="Boolean(configStore.config.debug)"
                @update:model-value="onToggleDebug"
              />
            </div>
          </div>
        </Transition>
      </div>
    </section>

    <!-- 5. About HollowX Card -->
    <article class="about-card">
      <div class="about-top">
        <M3ShapeBadge
          shape="softBurst"
          :size="54"
          bg="var(--md-primary-container)"
          fg="var(--md-on-primary-container)"
          animated
          slow-spin
        >
          <span
            class="material-symbols-outlined is-filled"
            style="font-size: 25px"
            aria-hidden="true"
          >
            shield_person
          </span>
        </M3ShapeBadge>
        <div class="set-copy">
          <h2 class="t-headline-md set-heading">HollowX</h2>
          <p class="t-body-sm set-sub">
            {{ configStore.moduleVersion || 'v2.0.3' }} • Device Identity &amp; Privacy
          </p>
        </div>
      </div>
      <div class="about-pills">
        <span class="about-pill t-mono-sm">54,827 Phones</span>
        <span class="about-pill t-mono-sm">1,670 Carriers</span>
        <span class="about-pill t-mono-sm">Browser Privacy</span>
        <span class="about-pill t-mono-sm">Streaming HD</span>
        <span class="about-pill t-mono-sm">Auto-Recovery</span>
        <span class="about-pill t-mono-sm">Global + Per-App</span>
      </div>
    </article>

    <M3Sheet
      v-model="resetConfirmOpen"
      title="Reset All Settings"
      subtitle="Return to clean defaults"
    >
      <p class="t-body-md reset-copy">
        This clears all app customizations and saved profiles, returning HollowX to its clean
        default state (Main Profile off).
      </p>
      <template #footer>
        <button
          type="button"
          class="st-pill-btn st-pill-btn--surface st-pill-btn--lg"
          @click="resetConfirmOpen = false"
        >
          Cancel
        </button>
        <button
          type="button"
          class="st-pill-btn st-pill-btn--error st-pill-btn--lg"
          :disabled="resettingConfig"
          @click="confirmResetConfig"
        >
          {{ resettingConfig ? 'Resetting...' : 'Reset Now' }}
        </button>
      </template>
    </M3Sheet>
  </main>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import TopAppBar from '../components/m3/TopAppBar.vue'
import M3Segmented from '../components/m3/M3Segmented.vue'
import M3Switch from '../components/m3/M3Switch.vue'
import M3Sheet from '../components/m3/M3Sheet.vue'
import M3ShapeBadge from '../components/m3/M3ShapeBadge.vue'
import { useConfigStore } from '../stores/config'
import { useSettingsStore } from '../stores/settings'
import { useSsaidStore } from '../stores/ssaid'
import { useNavigationStore } from '../stores/navigation'
import type { Config, ContrastLevel, MotionScheme, Settings, ShapeScale } from '../types'
import { ACCENT_SEEDS, FONT_OPTIONS } from '../utils/theme'
import { onColorFor } from '../utils/m3eColor'
import {
  convertPropertyTextToTemplate,
  convertZipEntriesToTemplate,
} from '../utils/propsToTemplate'
import { saveExportFile } from '../utils/ksu'
import { readZipEntries } from '../utils/zipReader'
import { showToast } from '../utils/toast'

const configStore = useConfigStore()
const settingsStore = useSettingsStore()
const ssaidStore = useSsaidStore()
const navStore = useNavigationStore()

const restoringSsaid = ref(false)
const resetConfirmOpen = ref(false)
const resettingConfig = ref(false)
const showAdvanced = ref(false)
const convertInput = ref<{ click: () => void; value: string } | null>(null)
const backupInput = ref<{ click: () => void; value: string } | null>(null)

const activeSeedLabel = computed(() => {
  if (settingsStore.accentSeed === 'custom') return settingsStore.customSeedHex
  const found = ACCENT_SEEDS.find((s) => s.id === settingsStore.accentSeed)
  return found ? found.label : 'Teal'
})

function onThemeChange(val: string) {
  settingsStore.setTheme(val as Settings['theme'])
}

function onCustomSeedInput(e: Event) {
  const input = e.target as unknown as { value?: string }
  if (input?.value) {
    settingsStore.setCustomSeedHex(input.value)
  }
}

function onContrastChange(val: string) {
  settingsStore.setContrast(val as ContrastLevel)
}

function onShapeScaleChange(val: string) {
  settingsStore.setShapeScale(val as ShapeScale)
}

function onMotionChange(val: string) {
  settingsStore.setMotionScheme(val as MotionScheme)
}

async function onToggleStealth(
  flag: 'stealth_boot_state' | 'stealth_selinux' | 'stealth_adb_usb' | 'stealth_anti_emulator',
  next: boolean
) {
  try {
    const { liveSynced } = await configStore.setStealthFlag(flag, next)
    if (!liveSynced) {
      showToast(
        next
          ? 'Saved — live apply failed; restart phone to apply'
          : 'Saved — live restore failed; restart phone to restore original state',
        'error'
      )
      return
    }
    showToast(next ? 'Stealth protection turned on' : 'Turned off — original state restored')
  } catch {
    showToast('Could not update stealth setting', 'error')
  }
}

async function onToggleBootGuard(next: boolean) {
  try {
    await ssaidStore.setBootGuard(next)
    showToast(next ? 'Auto-Recovery enabled' : 'Auto-Recovery disabled')
  } catch {
    showToast('Could not update Auto-Recovery', 'error')
  }
}

async function onRestoreSsaid() {
  restoringSsaid.value = true
  try {
    await ssaidStore.restoreAll()
    showToast('Original App IDs restored — restart phone to apply', 'success')
  } catch {
    showToast('Could not restore App IDs', 'error')
  } finally {
    restoringSsaid.value = false
  }
}

async function confirmResetConfig() {
  resettingConfig.value = true
  try {
    await configStore.resetToDefaultConfig()
    resetConfirmOpen.value = false
    showToast('All settings reset to clean defaults', 'success')
  } catch {
    showToast('Could not reset settings', 'error')
  } finally {
    resettingConfig.value = false
  }
}

async function onToggleDefaultUnmount(next: boolean) {
  try {
    await configStore.setDefaultForceDenylistUnmount(next)
    showToast(next ? 'Extra root isolation enabled' : 'Extra root isolation disabled')
  } catch {
    showToast('Could not update setting', 'error')
  }
}

async function onToggleDebug(next: boolean) {
  try {
    await configStore.setDebug(next)
    showToast(next ? 'Diagnostic logging enabled' : 'Diagnostic logging disabled')
  } catch {
    showToast('Could not update diagnostic logging', 'error')
  }
}

function triggerConvertFile() {
  convertInput.value?.click()
}

async function onConvertFile(e: Event) {
  const target = e.target as unknown as { files?: FileList; value: string }
  const file = target.files?.[0]
  if (!file) return
  try {
    const lower = file.name.toLowerCase()
    const res = lower.endsWith('.zip')
      ? convertZipEntriesToTemplate(await readZipEntries(await file.arrayBuffer()))
      : convertPropertyTextToTemplate(await file.text())

    const name = res.name || file.name.replace(/\.(prop|txt|zip)$/i, '') || 'Converted Device'
    await configStore.setTemplate(name, res.template)
    showToast(`Converted & saved "${name}"`, 'success')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to convert file', 'error')
  } finally {
    target.value = ''
  }
}

async function exportFullBackup() {
  try {
    const payload = JSON.stringify(
      {
        version: 1,
        exportedAt: new Date().toISOString(),
        config: configStore.config,
        ssaidEnabled: ssaidStore.enabled,
        ssaidTargets: ssaidStore.targets,
      },
      null,
      2
    )
    const day = new Date().toISOString().slice(0, 10).replace(/-/g, '')
    const saved = await saveExportFile(`hollowx-backup-${day}.json`, payload, 'application/json')
    showToast(`Backup saved to ${saved}`, 'success')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to export backup', 'error')
  }
}

function triggerBackupImport() {
  backupInput.value?.click()
}

async function onRestoreBackupFile(e: Event) {
  const target = e.target as unknown as { files?: FileList; value: string }
  const file = target.files?.[0]
  if (!file) return
  try {
    const parsed = JSON.parse(await file.text()) as {
      config?: Config
      ssaidEnabled?: boolean
      ssaidTargets?: { package: string; ssaid: string }[]
    }
    if (!parsed || typeof parsed !== 'object' || !parsed.config) {
      throw new Error('Invalid HollowX backup file')
    }
    await configStore.replaceConfig(parsed.config)
    if (Array.isArray(parsed.ssaidTargets)) {
      for (const item of parsed.ssaidTargets) {
        if (item?.package && item?.ssaid) {
          await ssaidStore.setTarget(item.package, item.ssaid)
        }
      }
    }
    if (typeof parsed.ssaidEnabled === 'boolean') {
      await ssaidStore.setEnabled(parsed.ssaidEnabled)
    }
    showToast('Backup restored successfully', 'success')
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to restore backup', 'error')
  } finally {
    target.value = ''
  }
}
</script>

<style scoped>
.set-block-row {
  padding: 15px 16px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.set-callout {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 12px 14px;
  border-radius: var(--md-shape-md);
  background: var(--md-surface-container);
  color: var(--md-on-surface-variant);
  line-height: 1.45;
}

.set-callout .material-symbols-outlined {
  color: var(--md-primary);
  flex-shrink: 0;
  margin-top: 1px;
}

.set-row-inline {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.seed-hex-pill {
  padding: 4px 10px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  color: var(--md-on-surface-variant);
  flex-shrink: 0;
}

.seed-row {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.seed-dot {
  position: relative;
  width: 42px;
  height: 42px;
  border-radius: var(--md-shape-full);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 2.5px solid transparent;
  cursor: pointer;
  transition:
    transform var(--dur-spring) var(--ease-spring),
    border-color var(--dur-state) var(--ease-state),
    border-radius var(--dur-spring) var(--ease-spring);
}

.seed-dot:hover {
  transform: scale(1.07);
}

.seed-dot:active {
  transform: scale(0.92);
}

.seed-dot.is-selected {
  border-color: var(--md-on-surface);
  border-radius: 14px;
  transform: scale(1.06);
}

.seed-dot--custom {
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.25);
}

.seed-color-input {
  position: absolute;
  inset: 0;
  opacity: 0;
  width: 100%;
  height: 100%;
  cursor: pointer;
}

.seed-check {
  color: inherit;
  pointer-events: none;
  animation: m3-pop-in var(--dur-spring-fast) var(--ease-spring-fast) both;
}

.font-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.font-card {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border-radius: var(--md-shape-md);
  background: var(--md-surface-container);
  border: 1.5px solid transparent;
  text-align: left;
  transition:
    background var(--dur-state) var(--ease-state),
    border-color var(--dur-state) var(--ease-state),
    border-radius var(--dur-spring) var(--ease-spring),
    transform var(--dur-spring-fast) var(--ease-spring-fast);
}

.font-card:hover {
  background: var(--md-surface-container-high);
}

.font-card:active {
  transform: scale(0.97);
}

.font-card.is-selected {
  background: var(--md-primary-container-soft);
  border-color: var(--md-primary);
  border-radius: var(--md-shape-lg);
}

.font-sample {
  width: 36px;
  height: 36px;
  border-radius: 12px;
  background: var(--md-surface-container-high);
  color: var(--md-on-surface);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 18px;
  font-weight: 700;
  flex-shrink: 0;
  transition:
    background var(--dur-state) var(--ease-state),
    color var(--dur-state) var(--ease-state),
    border-radius var(--dur-spring) var(--ease-spring);
}

.font-card.is-selected .font-sample {
  background: var(--md-primary);
  color: var(--md-on-primary);
  border-radius: var(--md-shape-full);
}

.font-meta {
  min-width: 0;
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.font-name {
  color: var(--md-on-surface);
}

.font-desc {
  color: var(--md-on-surface-variant);
  font-size: 11.5px;
}

.set-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 14px 16px;
}

.set-action-row {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 14px 16px;
  text-align: left;
}

.set-action-row:hover {
  background: var(--md-surface-container);
}

.adv-sub-group {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.set-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  flex: 1;
}

.set-heading {
  margin: 0;
  color: var(--md-on-surface);
}

.set-title {
  color: var(--md-on-surface);
}

.set-sub {
  margin: 0;
  color: var(--md-on-surface-variant);
}

.set-chev {
  color: var(--md-on-surface-variant);
  flex-shrink: 0;
  transition: transform var(--dur-spring) var(--ease-spring);
}

.set-chev.is-open {
  transform: rotate(180deg);
}

.backup-actions {
  flex-shrink: 0;
}

.sr-hidden {
  display: none;
}

.about-card {
  border-radius: var(--md-shape-lg);
  background: var(--md-surface-container-low);
  border: 1px solid var(--md-outline-subtle);
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.about-top {
  display: flex;
  align-items: center;
  gap: 14px;
}

.about-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.about-pill {
  padding: 5px 11px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  color: var(--md-on-surface-variant);
}

.reset-copy {
  margin: 0;
  color: var(--md-on-surface-variant);
}
</style>
