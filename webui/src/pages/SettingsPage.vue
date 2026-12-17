<template>
  <TopAppBar title="Settings" subtitle="Appearance, stealth & recovery" hide-reboot />

  <main class="st-main">
    <!-- 1. Appearance Card -->
    <article class="set-card">
      <div class="set-card-head">
        <span class="material-symbols-outlined set-ico" style="font-size: 20px" aria-hidden="true">
          palette
        </span>
        <h2 class="t-title-md set-heading">Appearance</h2>
      </div>

      <div class="set-block">
        <span class="t-label-md set-label">Theme</span>
        <M3Segmented
          :model-value="settingsStore.theme"
          :options="[
            { value: 'dark', label: 'Dark' },
            { value: 'light', label: 'Light' },
            { value: 'system', label: 'System' },
          ]"
          @update:model-value="onThemeChange"
        />
      </div>

      <div class="set-block">
        <span class="t-label-md set-label">Accent Seed</span>
        <div class="seed-row">
          <button
            v-for="seed in accentSeeds"
            :key="seed.id"
            type="button"
            class="seed-dot"
            :class="{ 'is-selected': settingsStore.accentSeed === seed.id }"
            :style="{ background: seed.swatch }"
            :aria-label="seed.label"
            @click="settingsStore.setAccentSeed(seed.id)"
          >
            <span
              v-if="settingsStore.accentSeed === seed.id"
              class="material-symbols-outlined seed-check"
              style="font-size: 16px"
            >
              check
            </span>
          </button>
        </div>
      </div>
    </article>

    <!-- 2. Stealth & Anti-Detection (HollowX Hardening) -->
    <article class="set-card">
      <div class="set-card-head">
        <span class="material-symbols-outlined set-ico" style="font-size: 20px" aria-hidden="true">
          shield_lock
        </span>
        <h2 class="t-title-md set-heading">Stealth &amp; Hardening</h2>
      </div>

      <div class="set-note t-body-sm">
        Applied via resetprop on boot and live-reverted immediately when toggled OFF. Keep toggles
        OFF if TrickyStore or Play Integrity Fix already handles them.
      </div>

      <div class="set-row">
        <div class="set-copy">
          <span class="t-title-sm set-title">Verified Boot &amp; Locked State</span>
          <span class="t-body-sm set-sub">
            Reports green verified boot &amp; locked bootloader (vbmeta/flash) for banking apps.
            Leave OFF if using TrickyStore or PIF.
          </span>
        </div>
        <M3Switch
          size="md"
          :model-value="Boolean(configStore.config.stealth_boot_state)"
          @update:model-value="onToggleStealth('stealth_boot_state', $event)"
        />
      </div>

      <div class="set-row">
        <div class="set-copy">
          <span class="t-title-sm set-title">SELinux Enforcing Props</span>
          <span class="t-body-sm set-sub">
            Masks abnormal bootmode flags &amp; reports enforcing SELinux state. Safe to keep ON for
            anti-cheat and banking checks.
          </span>
        </div>
        <M3Switch
          size="md"
          :model-value="Boolean(configStore.config.stealth_selinux)"
          @update:model-value="onToggleStealth('stealth_selinux', $event)"
        />
      </div>

      <div class="set-row">
        <div class="set-copy">
          <span class="t-title-sm set-title">Hide ADB &amp; USB Debug Props</span>
          <span class="t-body-sm set-sub">
            Hides USB debugging &amp; reports MTP-only state so apps don't block developer options.
            Turn OFF while using PC ADB or scrcpy.
          </span>
        </div>
        <M3Switch
          size="md"
          :model-value="Boolean(configStore.config.stealth_adb_usb)"
          @update:model-value="onToggleStealth('stealth_adb_usb', $event)"
        />
      </div>

      <div class="set-row">
        <div class="set-copy">
          <span class="t-title-sm set-title">Anti-Emulator &amp; Debuggable</span>
          <span class="t-body-sm set-sub">
            Forces ro.debuggable=0 &amp; clears QEMU emulator flags so custom ROMs aren't flagged as
            emulators or debug builds.
          </span>
        </div>
        <M3Switch
          size="md"
          :model-value="Boolean(configStore.config.stealth_anti_emulator)"
          @update:model-value="onToggleStealth('stealth_anti_emulator', $event)"
        />
      </div>
    </article>

    <!-- 3. Safety & Recovery Card -->
    <article class="set-card">
      <div class="set-card-head">
        <span class="material-symbols-outlined set-ico" style="font-size: 20px" aria-hidden="true">
          verified_user
        </span>
        <h2 class="t-title-md set-heading">Safety &amp; Recovery</h2>
      </div>

      <div class="set-row">
        <div class="set-copy">
          <span class="t-title-sm set-title">Boot-Guard Auto-Recovery</span>
          <span class="t-body-sm set-sub"
            >Auto-pauses SSAID, Stealth Props & Zygisk after 2 failed boots</span
          >
        </div>
        <M3Switch
          size="md"
          :model-value="ssaidStore.bootGuardEnabled"
          @update:model-value="onToggleBootGuard"
        />
      </div>

      <button type="button" class="set-action-row" @click="navStore.requestHealthSheet()">
        <div class="set-copy">
          <span class="t-title-sm set-title">Prop Safety Auditor &amp; Logs</span>
          <span class="t-body-sm set-sub">Inspect active hooks, warnings &amp; Zygisk logs</span>
        </div>
        <span class="material-symbols-outlined set-chev" style="font-size: 20px"
          >chevron_right</span
        >
      </button>

      <div class="set-row">
        <div class="set-copy">
          <span class="t-title-sm set-title">Restore All Original Android IDs</span>
          <span class="t-body-sm set-sub"
            >Revert all per-app SSAID overrides to hardware defaults</span
          >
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

      <div class="set-row">
        <div class="set-copy">
          <span class="t-title-sm set-title">Reset Config to Default</span>
          <span class="t-body-sm set-sub">Clear all apps &amp; reset config.toml cleanly</span>
        </div>
        <button
          type="button"
          class="st-pill-btn st-pill-btn--error"
          @click="resetConfirmOpen = true"
        >
          Reset
        </button>
      </div>
    </article>

    <!-- 4. Engine & Tools Card -->
    <article class="set-card">
      <div class="set-card-head">
        <span class="material-symbols-outlined set-ico" style="font-size: 20px" aria-hidden="true">
          tune
        </span>
        <h2 class="t-title-md set-heading">Engine &amp; Tools</h2>
      </div>

      <div class="set-row">
        <div class="set-copy">
          <span class="t-title-sm set-title">Default Force Denylist Unmount</span>
          <span class="t-body-sm set-sub"
            >Apply mount-namespace stealth to all configured apps</span
          >
        </div>
        <M3Switch
          size="md"
          :model-value="Boolean(configStore.config.default_force_denylist_unmount)"
          @update:model-value="onToggleDefaultUnmount"
        />
      </div>

      <div class="set-row">
        <div class="set-copy">
          <span class="t-title-sm set-title">Debug Logging</span>
          <span class="t-body-sm set-sub">Write verbose hook trace to /data/adb/hollowx/logs</span>
        </div>
        <M3Switch
          size="md"
          :model-value="Boolean(configStore.config.debug)"
          @update:model-value="onToggleDebug"
        />
      </div>

      <div class="set-row">
        <div class="set-copy">
          <span class="t-title-sm set-title">Convert build.prop / ROM ZIP</span>
          <span class="t-body-sm set-sub"
            >Extract a complete device persona from any firmware file</span
          >
        </div>
        <button
          type="button"
          class="st-pill-btn st-pill-btn--secondary"
          @click="triggerConvertFile"
        >
          Import File
        </button>
        <input
          ref="convertInput"
          type="file"
          accept=".prop,.txt,.zip"
          class="sr-hidden"
          @change="onConvertFile"
        />
      </div>
      <div class="set-row">
        <div class="set-copy">
          <span class="t-title-sm set-title">Backup &amp; Restore Config</span>
          <span class="t-body-sm set-sub"
            >Export or restore all profiles, per-app shields, and SSAID targets</span
          >
        </div>
        <div class="backup-actions">
          <button type="button" class="st-pill-btn st-pill-btn--surface" @click="exportFullBackup">
            Export
          </button>
          <button
            type="button"
            class="st-pill-btn st-pill-btn--secondary"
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
    </article>

    <!-- 5. About HollowX Card -->
    <article class="set-card about-card">
      <div class="about-top">
        <div class="about-badge">
          <span class="material-symbols-outlined is-filled" style="font-size: 24px">
            shield_person
          </span>
        </div>
        <div class="set-copy">
          <h2 class="t-headline-md set-heading">HollowX</h2>
          <p class="t-body-sm set-sub">
            {{ configStore.moduleVersion || 'v2.0.0' }} • Per-Process COW Zygisk Engine
          </p>
        </div>
      </div>
      <div class="about-pills">
        <span class="about-pill t-mono-sm">54,827 Certified Devices</span>
        <span class="about-pill t-mono-sm">1,670 Carriers</span>
        <span class="about-pill t-mono-sm">Widevine DRM</span>
        <span class="about-pill t-mono-sm">BinderProxy Shields</span>
        <span class="about-pill t-mono-sm">Browser &amp; GPU Shield</span>
        <span class="about-pill t-mono-sm">Native PLT Hooks</span>
        <span class="about-pill t-mono-sm">Locale &amp; TimeZone</span>
        <span class="about-pill t-mono-sm">Global + Per-App</span>
      </div>
    </article>

    <M3Sheet v-model="resetConfirmOpen" title="Reset Configuration" subtitle="Clean factory state">
      <p class="t-body-md reset-copy">
        This clears all per-app overrides, saved profiles, and resets
        /data/adb/hollowx/config/config.toml to the clean default Pixel 9 Pro XL preset (Global
        off).
      </p>
      <template #footer>
        <button
          type="button"
          class="st-pill-btn st-pill-btn--surface"
          @click="resetConfirmOpen = false"
        >
          Cancel
        </button>
        <button
          type="button"
          class="st-pill-btn st-pill-btn--error"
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
import { ref } from 'vue'
import TopAppBar from '../components/m3/TopAppBar.vue'
import M3Segmented from '../components/m3/M3Segmented.vue'
import M3Switch from '../components/m3/M3Switch.vue'
import M3Sheet from '../components/m3/M3Sheet.vue'
import { useConfigStore } from '../stores/config'
import { useSettingsStore } from '../stores/settings'
import { useSsaidStore } from '../stores/ssaid'
import { useNavigationStore } from '../stores/navigation'
import type { AccentSeed, Config, Settings } from '../types'
import {
  convertPropertyTextToTemplate,
  convertZipEntriesToTemplate,
} from '../utils/propsToTemplate'
import { readZipEntries } from '../utils/zipReader'
import { showToast } from '../utils/toast'

const configStore = useConfigStore()
const settingsStore = useSettingsStore()
const ssaidStore = useSsaidStore()
const navStore = useNavigationStore()

const restoringSsaid = ref(false)
const resetConfirmOpen = ref(false)
const resettingConfig = ref(false)
const convertInput = ref<{ click: () => void; value: string } | null>(null)
const backupInput = ref<{ click: () => void; value: string } | null>(null)

const accentSeeds: { id: AccentSeed; label: string; swatch: string }[] = [
  { id: 'emerald', label: 'Cyan (Default)', swatch: '#85D2E0' },
  { id: 'cobalt', label: 'Cobalt Blue', swatch: '#8AB4F8' },
  { id: 'violet', label: 'Violet', swatch: '#CFBCFF' },
  { id: 'amber', label: 'Copper Amber', swatch: '#FDB87C' },
  { id: 'crimson', label: 'Rose Crimson', swatch: '#FFB1C8' },
]

function onThemeChange(val: string) {
  settingsStore.setTheme(val as Settings['theme'])
}

async function onToggleStealth(
  flag: 'stealth_boot_state' | 'stealth_selinux' | 'stealth_adb_usb' | 'stealth_anti_emulator',
  next: boolean
) {
  try {
    await configStore.setStealthFlag(flag, next)
    showToast(next ? 'Stealth hardening applied' : 'Stealth disabled — original props restored')
  } catch {
    showToast('Failed to update stealth setting', 'error')
  }
}

async function onToggleBootGuard(next: boolean) {
  try {
    await ssaidStore.setBootGuard(next)
    showToast(next ? 'Boot-Guard enabled' : 'Boot-Guard disabled')
  } catch {
    showToast('Failed to update Boot-Guard', 'error')
  }
}

async function onRestoreSsaid() {
  restoringSsaid.value = true
  try {
    await ssaidStore.restoreAll()
    showToast('All original Android IDs restored (reboot to apply)', 'success')
  } catch {
    showToast('Failed to restore Android IDs', 'error')
  } finally {
    restoringSsaid.value = false
  }
}

async function confirmResetConfig() {
  resettingConfig.value = true
  try {
    await configStore.resetToDefaultConfig()
    resetConfirmOpen.value = false
    showToast('Configuration reset to clean defaults', 'success')
  } catch {
    showToast('Failed to reset config', 'error')
  } finally {
    resettingConfig.value = false
  }
}

async function onToggleDefaultUnmount(next: boolean) {
  try {
    await configStore.setDefaultForceDenylistUnmount(next)
    showToast(next ? 'Default denylist unmount enabled' : 'Default denylist unmount disabled')
  } catch {
    showToast('Failed to update setting', 'error')
  }
}

async function onToggleDebug(next: boolean) {
  try {
    await configStore.setDebug(next)
    showToast(next ? 'Debug logging enabled' : 'Debug logging disabled')
  } catch {
    showToast('Failed to update debug logging', 'error')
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

function exportFullBackup() {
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
    const blob = new Blob([payload], { type: 'application/json' })
    const url = globalThis.URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    const day = new Date().toISOString().slice(0, 10).replace(/-/g, '')
    a.download = `hollowx-backup-${day}.json`
    a.click()
    globalThis.URL.revokeObjectURL(url)
    showToast('Backup exported', 'success')
  } catch {
    showToast('Failed to export backup', 'error')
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
.set-card {
  border-radius: 16px;
  background: var(--md-surface-container-low);
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.set-card-head {
  display: flex;
  align-items: center;
  gap: 10px;
}

.set-ico {
  color: var(--md-primary);
}

.set-note {
  padding: 10px 12px;
  border-radius: 12px;
  background: var(--md-surface-container);
  color: var(--md-on-surface-variant);
  line-height: 1.45;
}

.set-heading {
  margin: 0;
  color: var(--md-on-surface);
}

.set-block {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.set-label {
  color: var(--md-on-surface-variant);
}

.seed-row {
  display: flex;
  align-items: center;
  gap: 12px;
}

.seed-dot {
  width: 36px;
  height: 36px;
  border-radius: 9999px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 2px solid transparent;
  transition: transform var(--dur-state) var(--ease-state);
}

.seed-dot.is-selected {
  border-color: var(--md-on-surface);
  transform: scale(1.06);
}

.seed-check {
  color: #0b0f10;
}

.set-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding-top: 8px;
  border-top: 1px solid rgba(63, 72, 74, 0.25);
}

.set-action-row {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding-top: 10px;
  border-top: 1px solid rgba(63, 72, 74, 0.25);
  text-align: left;
}

.set-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  flex: 1;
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
}

.backup-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.sr-hidden {
  display: none;
}

.about-top {
  display: flex;
  align-items: center;
  gap: 12px;
}

.about-badge {
  width: 44px;
  height: 44px;
  border-radius: 14px;
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.about-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.about-pill {
  padding: 4px 10px;
  border-radius: 9999px;
  background: var(--md-surface-container-high);
  color: var(--md-on-surface-variant);
}

.reset-copy {
  margin: 0;
  color: var(--md-on-surface-variant);
}
</style>
