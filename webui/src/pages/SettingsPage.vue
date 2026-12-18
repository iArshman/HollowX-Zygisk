<template>
  <TopAppBar title="Settings" hide-reboot />

  <main class="st-main m3-stagger">
    <!-- 1. Appearance (Dark default, Glass / Solid, 4 Palettes) -->
    <section class="m3-section" aria-labelledby="sec-appearance">
      <div class="m3-section-header">
        <span id="sec-appearance" class="t-label-sm m3-section-kicker">Appearance</span>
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

        <!-- Surface Style: iOS Frosted Glass vs Solid -->
        <div class="m3-group-item set-block-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Surface Style</span>
            <span class="t-body-sm set-sub">Frosted translucent glass or solid cards</span>
          </div>
          <M3Segmented
            :model-value="settingsStore.surfaceStyle"
            :options="[
              {
                value: 'glass',
                label: 'Glass',
                svgPath:
                  'M12 2L2 7l10 5 10-5-10-5zm0 11.5L4.4 9.7 2 11l10 5 10-5-2.4-1.3L12 13.5zm0 4L4.4 13.7 2 15l10 5 10-5-2.4-1.3L12 17.5z',
              },
              {
                value: 'solid',
                label: 'Solid',
                svgPath: 'M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z',
              },
            ]"
            @update:model-value="onSurfaceChange"
          />
        </div>

        <!-- Color Palette: Teal, Green, Mono, Blue -->
        <div class="m3-group-item set-block-row">
          <div class="set-row-inline">
            <span class="t-title-sm set-title">Color Palette</span>
            <span class="t-mono-sm seed-hex-pill">{{ activeSeedLabel }}</span>
          </div>

          <div class="seed-grid" role="radiogroup" aria-label="Accent color palette">
            <button
              v-for="seed in ACCENT_SEEDS"
              :key="seed.id"
              type="button"
              role="radio"
              :aria-checked="settingsStore.accentSeed === seed.id"
              class="seed-pill"
              :class="{ 'is-selected': settingsStore.accentSeed === seed.id }"
              @click="settingsStore.setAccentSeed(seed.id)"
            >
              <span
                class="seed-swatch"
                :style="{ background: seed.swatch, color: onColorFor(seed.swatch) }"
              >
                <span
                  v-if="settingsStore.accentSeed === seed.id"
                  class="material-symbols-outlined seed-check"
                  style="font-size: 16px"
                  aria-hidden="true"
                >
                  check
                </span>
              </span>
              <span class="t-label-md seed-label">{{ seed.label }}</span>
            </button>
          </div>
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
          Applied at boot via resetprop and restored automatically when toggled off. Leave off if
          another root-hiding module manages these properties.
        </span>
      </div>

      <div class="m3-group">
        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Hide Unlocked Bootloader</span>
            <span class="t-body-sm set-sub">
              Spoof verifiedbootstate, flash.locked &amp; vbmeta properties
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
            <span class="t-title-sm set-title">Spoof SELinux &amp; Boot Properties</span>
            <span class="t-body-sm set-sub">
              Hide debuggable, secure, and modified boot security flags
            </span>
          </div>
          <M3Switch
            size="md"
            aria-label="Spoof SELinux and Boot Properties"
            :model-value="Boolean(configStore.config.stealth_selinux)"
            @update:model-value="onToggleStealth('stealth_selinux', $event)"
          />
        </div>

        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Hide ADB / USB Debugging</span>
            <span class="t-body-sm set-sub">
              Mask USB debug properties from apps (disable when using ADB)
            </span>
          </div>
          <M3Switch
            size="md"
            aria-label="Hide ADB and USB Debugging"
            :model-value="Boolean(configStore.config.stealth_adb_usb)"
            @update:model-value="onToggleStealth('stealth_adb_usb', $event)"
          />
        </div>

        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Hide Emulator &amp; Custom ROM Traces</span>
            <span class="t-body-sm set-sub">
              Clear QEMU, LineageOS, and custom ROM property indicators
            </span>
          </div>
          <M3Switch
            size="md"
            aria-label="Hide Emulator and Custom ROM Traces"
            :model-value="Boolean(configStore.config.stealth_anti_emulator)"
            @update:model-value="onToggleStealth('stealth_anti_emulator', $event)"
          />
        </div>
      </div>
    </section>

    <!-- 3. Boot-Guard & Recovery -->
    <section class="m3-section" aria-labelledby="sec-safety">
      <div class="m3-section-header">
        <span id="sec-safety" class="t-label-sm m3-section-kicker">Boot-Guard &amp; Recovery</span>
      </div>

      <div class="m3-group">
        <div class="m3-group-item set-row">
          <div class="set-copy">
            <span class="t-title-sm set-title">Boot-Guard</span>
            <span class="t-body-sm set-sub">
              Automatically enter safe_mode after 2 consecutive incomplete boots
            </span>
          </div>
          <M3Switch
            size="md"
            aria-label="Boot-Guard"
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
            <span class="t-title-sm set-title">Boot-Guard Status &amp; Module Logs</span>
            <span class="t-body-sm set-sub"
              >Inspect config audit, hollowx.log &amp; bootguard log</span
            >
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
            <span class="t-title-sm set-title">Restore Stock Android IDs (SSAID)</span>
            <span class="t-body-sm set-sub">
              Revert all per-app SSAID edits back to original backup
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
            <span class="t-title-sm set-title">Reset Config</span>
            <span class="t-body-sm set-sub">Reset config.toml to clean defaults</span>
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
            <span class="t-body-sm set-sub">Export or restore profiles, app rules, and SSAIDs</span>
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
            <span class="t-title-sm set-title">Import build.prop / ROM ZIP</span>
            <span class="t-body-sm set-sub">Convert a firmware dump into a reusable profile</span>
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
            <span class="t-body-sm set-sub">Denylist unmount &amp; debug logging</span>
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
                <span class="t-title-sm set-title">Force Denylist Unmount by Default</span>
                <span class="t-body-sm set-sub">
                  Apply force_denylist_unmount automatically on spoofed apps
                </span>
              </div>
              <M3Switch
                size="md"
                aria-label="Force Denylist Unmount by Default"
                :model-value="Boolean(configStore.config.default_force_denylist_unmount)"
                @update:model-value="onToggleDefaultUnmount"
              />
            </div>

            <div class="m3-group-item set-row">
              <div class="set-copy">
                <span class="t-title-sm set-title">Debug Logging</span>
                <span class="t-body-sm set-sub"
                  >Write verbose Zygisk/companion traces to hollowx.log</span
                >
              </div>
              <M3Switch
                size="md"
                aria-label="Debug Logging"
                :model-value="Boolean(configStore.config.debug)"
                @update:model-value="onToggleDebug"
              />
            </div>
          </div>
        </Transition>
      </div>
    </section>

    <!-- 5. About HollowX -->
    <article class="about-card">
      <div class="about-top">
        <M3ShapeBadge
          shape="cookie9"
          :size="44"
          bg="var(--md-primary-container)"
          fg="var(--md-on-primary-container)"
        >
          <span
            class="material-symbols-outlined is-filled"
            style="font-size: 22px"
            aria-hidden="true"
          >
            shield_person
          </span>
        </M3ShapeBadge>
        <div class="set-copy">
          <h2 class="t-title-md set-heading">HollowX</h2>
          <p class="t-mono-sm set-sub">{{ cleanVersion }}</p>
        </div>
      </div>
      <div class="about-pills">
        <span class="about-pill t-mono-sm">54,827 Devices</span>
        <span class="about-pill t-mono-sm">1,670 Carriers</span>
        <span class="about-pill t-mono-sm">Per-App SSAID</span>
        <span class="about-pill t-mono-sm">Widevine DRM</span>
        <span class="about-pill t-mono-sm">Boot-Guard</span>
        <span class="about-pill t-mono-sm">Global + Per-App</span>
      </div>
    </article>

    <M3Sheet v-model="resetConfirmOpen" title="Reset Config">
      <p class="t-body-md reset-copy">
        This clears all per-app overrides and saved profiles, returning config.toml to clean
        defaults with Global Spoof off.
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
import type { Config, Settings, SurfaceStyle } from '../types'
import { ACCENT_SEEDS } from '../utils/theme'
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

const cleanVersion = computed(() => {
  const raw = (configStore.moduleVersion || 'v2.0.4').trim()
  const match = raw.match(/^(v?\d+\.\d+(?:\.\d+)?)/i)
  return match ? match[1] : raw.split(/[\s(-]/)[0] || 'v2.0.4'
})

const activeSeedLabel = computed(() => {
  const found = ACCENT_SEEDS.find((s) => s.id === settingsStore.accentSeed)
  return found ? found.label : 'Teal'
})

function onThemeChange(val: string) {
  settingsStore.setTheme(val as Settings['theme'])
}

function onSurfaceChange(val: string) {
  settingsStore.setSurfaceStyle(val === 'solid' ? 'solid' : ('glass' as SurfaceStyle))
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
          ? 'Saved — live apply failed; reboot to apply'
          : 'Saved — live restore failed; reboot to restore',
        'error'
      )
      return
    }
    showToast(next ? 'Stealth prop enabled' : 'Stealth prop disabled — restored')
  } catch {
    showToast('Could not update stealth setting', 'error')
  }
}

async function onToggleBootGuard(next: boolean) {
  try {
    await ssaidStore.setBootGuard(next)
    showToast(next ? 'Boot-Guard enabled' : 'Boot-Guard disabled')
  } catch {
    showToast('Could not update Boot-Guard', 'error')
  }
}

async function onRestoreSsaid() {
  restoringSsaid.value = true
  try {
    await ssaidStore.restoreAll()
    showToast('Original Android IDs (SSAID) restored — reboot to apply', 'success')
  } catch {
    showToast('Could not restore Android IDs (SSAID)', 'error')
  } finally {
    restoringSsaid.value = false
  }
}

async function confirmResetConfig() {
  resettingConfig.value = true
  try {
    const { liveSynced } = await configStore.resetToDefaultConfig()
    resetConfirmOpen.value = false
    showToast(
      liveSynced
        ? 'Config reset to clean defaults'
        : 'Config reset — live stealth restore failed; reboot to apply',
      liveSynced ? 'success' : 'error'
    )
  } catch {
    showToast('Could not reset config', 'error')
  } finally {
    resettingConfig.value = false
  }
}

async function onToggleDefaultUnmount(next: boolean) {
  try {
    await configStore.setDefaultForceDenylistUnmount(next)
    showToast(next ? 'Force denylist unmount enabled' : 'Force denylist unmount disabled')
  } catch {
    showToast('Could not update setting', 'error')
  }
}

async function onToggleDebug(next: boolean) {
  try {
    await configStore.setDebug(next)
    showToast(next ? 'Debug logging enabled' : 'Debug logging disabled')
  } catch {
    showToast('Could not update debug logging', 'error')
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
    const { liveSynced } = await configStore.replaceConfig(parsed.config)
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
    showToast(
      liveSynced
        ? 'Backup restored successfully'
        : 'Backup restored — live stealth sync failed; reboot to apply',
      liveSynced ? 'success' : 'error'
    )
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Failed to restore backup', 'error')
  } finally {
    target.value = ''
  }
}
</script>

<style scoped>
.set-block-row {
  padding: 13px 15px;
  display: flex;
  flex-direction: column;
  gap: 9px;
}

.set-callout {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 11px 13px;
  border-radius: var(--md-shape-md);
  background: var(--surface-card);
  backdrop-filter: var(--surface-blur);
  -webkit-backdrop-filter: var(--surface-blur);
  border: 1px solid var(--surface-card-border);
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
  padding: 3px 9px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  color: var(--md-on-surface-variant);
  flex-shrink: 0;
}

.seed-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 8px;
}

.seed-pill {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding: 10px 6px;
  border-radius: var(--md-shape-md);
  background: var(--md-surface-container);
  border: 1.5px solid transparent;
  transition:
    background var(--dur-state) var(--ease-state),
    border-color var(--dur-state) var(--ease-state),
    transform var(--dur-spring-fast) var(--ease-spring-fast);
}

.seed-pill:active {
  transform: scale(0.95);
}

.seed-pill.is-selected {
  background: var(--md-primary-container-soft);
  border-color: var(--md-primary);
}

.seed-swatch {
  width: 30px;
  height: 30px;
  border-radius: var(--md-shape-full);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  transition:
    border-radius var(--dur-spring) var(--ease-spring),
    transform var(--dur-spring) var(--ease-spring);
}

.seed-pill.is-selected .seed-swatch {
  border-radius: 10px;
  transform: scale(1.06);
}

.seed-check {
  color: inherit;
  animation: m3-pop-in var(--dur-spring-fast) var(--ease-spring-fast) both;
}

.seed-label {
  color: var(--md-on-surface);
}

.set-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 15px;
}

.set-action-row {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 15px;
  text-align: left;
}

.set-action-row:hover {
  background: var(--surface-card-hover);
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
  background: var(--surface-card);
  backdrop-filter: var(--surface-blur);
  -webkit-backdrop-filter: var(--surface-blur);
  border: 1px solid var(--surface-card-border);
  box-shadow: var(--surface-card-shadow);
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.about-top {
  display: flex;
  align-items: center;
  gap: 12px;
}

.about-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.about-pill {
  padding: 4px 10px;
  border-radius: var(--md-shape-full);
  background: var(--md-surface-container-high);
  color: var(--md-on-surface-variant);
}

.reset-copy {
  margin: 0;
  color: var(--md-on-surface-variant);
}
</style>
