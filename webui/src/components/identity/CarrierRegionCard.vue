<!--
  SPDX-License-Identifier: GPL-3.0-or-later
  Copyright (c) 2025-2026 Seyud
  Device Faker: https://github.com/Seyud/device_faker
  Carrier/PLMN catalog (1,670 operators) & property mapping adapted from Guise (https://github.com/Lecheeel/Guise, Apache-2.0, Lecheeel)
-->
<template>
  <section class="m3-card section-card m3-stagger-2">
    <div class="section-head">
      <div class="section-title-group">
        <div class="tonal-icon">
          <RadioTower :size="20" />
        </div>
        <div>
          <h3 class="section-title">{{ t('identity.carrier.title') }}</h3>
          <p class="section-desc">{{ t('identity.carrier.desc') }}</p>
        </div>
      </div>
    </div>

    <!-- 1-Tap Quick Region Presets -->
    <div class="quick-region-block">
      <span class="field-label">{{ t('identity.carrier.quick_presets') }}</span>
      <div class="preset-buttons">
        <button
          v-for="preset in REGION_QUICK_PRESETS"
          :key="preset.id"
          type="button"
          class="region-btn"
          :class="{ active: activePresetId === preset.id }"
          @click="applyQuickPreset(preset)"
        >
          {{ preset.label }}
        </button>
      </div>
    </div>

    <div class="carrier-editor">
      <div class="editor-grid">
        <div class="field-block">
          <label class="field-label" for="carrier-pkg-select">{{
            t('identity.carrier.pkg_label')
          }}</label>
          <el-select
            id="carrier-pkg-select"
            v-model="targetPackage"
            filterable
            allow-create
            default-first-option
            clearable
            :placeholder="t('identity.ssaid.pkg_placeholder')"
            class="full-width"
          >
            <el-option
              v-for="app in appChoices"
              :key="app.packageName"
              :label="`${app.appName} (${app.packageName})`"
              :value="app.packageName"
            />
          </el-select>
        </div>

        <div class="field-block">
          <label class="field-label" for="carrier-search-select">
            {{ t('identity.carrier.catalog_label', { count: operatorCountLabel }) }}
          </label>
          <el-select
            id="carrier-search-select"
            v-model="selectedOperatorKey"
            filterable
            remote
            clearable
            :remote-method="handleOperatorSearch"
            :loading="loadingOperators"
            :placeholder="t('identity.carrier.catalog_placeholder')"
            class="full-width"
            @focus="ensureOperatorsLoaded"
            @change="onSelectOperator"
          >
            <el-option
              v-for="op in visibleOperators"
              :key="`${op.country}:${op.plmn}`"
              :label="`${op.country.toUpperCase()} · ${op.name} (${op.plmn})`"
              :value="`${op.country}:${op.plmn}`"
            />
          </el-select>
        </div>
      </div>

      <div class="editor-grid editor-grid--four">
        <div class="field-block">
          <label class="field-label" for="carrier-name-input">{{
            t('identity.carrier.name_label')
          }}</label>
          <el-input id="carrier-name-input" v-model="carrierName" placeholder="T-Mobile" />
        </div>
        <div class="field-block">
          <label class="field-label" for="carrier-plmn-input">{{
            t('identity.carrier.plmn_label')
          }}</label>
          <el-input
            id="carrier-plmn-input"
            v-model="plmn"
            placeholder="310260"
            class="mono-tabular"
          />
        </div>
        <div class="field-block">
          <label class="field-label" for="carrier-country-input">{{
            t('identity.carrier.country_label')
          }}</label>
          <el-input
            id="carrier-country-input"
            v-model="countryIso"
            maxlength="2"
            placeholder="us"
            class="mono-tabular"
          />
        </div>
        <div class="field-block">
          <label class="field-label" for="carrier-locale-input">{{
            t('identity.carrier.locale_label')
          }}</label>
          <el-input
            id="carrier-locale-input"
            v-model="localeVal"
            placeholder="en-US"
            class="mono-tabular"
          />
        </div>
      </div>

      <div class="field-block">
        <label class="field-label" for="carrier-tz-input">{{
          t('identity.carrier.timezone_label')
        }}</label>
        <el-input
          id="carrier-tz-input"
          v-model="timezoneVal"
          placeholder="America/New_York"
          class="mono-tabular"
        />
      </div>

      <div class="editor-actions">
        <button
          class="m3-filled-btn"
          type="button"
          :disabled="!canApply"
          @click="handleApplyCarrierRegion"
        >
          <Globe2 :size="18" />
          {{ t('identity.carrier.btn_apply') }}
        </button>
      </div>
    </div>

    <!-- Active Per-App Carrier/Region Overrides -->
    <div v-if="activeCarrierApps.length > 0" class="targets-list">
      <div v-for="item in activeCarrierApps" :key="item.package" class="target-row">
        <div class="target-info">
          <span class="target-app-name">{{ resolveAppName(item.package) }}</span>
          <span class="target-meta mono-tabular">
            {{ item.summary }}
          </span>
        </div>
        <button
          class="m3-outlined-btn icon-only-btn danger-btn"
          type="button"
          :title="t('common.delete')"
          @click="handleClearCarrier(item.package)"
        >
          <Trash2 :size="16" />
        </button>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { Globe2, RadioTower, Trash2 } from '@lucide/vue'
import { toast } from 'kernelsu-alt'
import { useAppsStore } from '../../stores/apps'
import { useConfigStore } from '../../stores/config'
import { useI18n } from '../../utils/i18n'
import {
  buildRegionCarrierProps,
  CARRIER_REGION_PROP_KEYS,
  COUNTRY_LOCALE_TZ,
  loadGuiseOperators,
  REGION_QUICK_PRESETS,
  type GuiseOperatorEntry,
  type RegionQuickPreset,
} from '../../utils/guiseCatalogs'
import type { AppConfig, CustomProps } from '../../types'

const appsStore = useAppsStore()
const configStore = useConfigStore()
const { t } = useI18n()

const targetPackage = ref('')
const selectedOperatorKey = ref('')
const activePresetId = ref('')
const carrierName = ref('T-Mobile')
const plmn = ref('310260')
const countryIso = ref('us')
const timezoneVal = ref('America/New_York')
const localeVal = ref('en-US')

const allOperators = ref<GuiseOperatorEntry[]>([])
const loadingOperators = ref(false)
const operatorSearchQuery = ref('')

const appChoices = computed(() => appsStore.installedApps.slice(0, 200))

const appNameByPkg = computed(() => {
  const map = new Map<string, string>()
  for (const app of appsStore.installedApps) {
    map.set(app.packageName, app.appName)
  }
  return map
})

const operatorCountLabel = computed(() =>
  allOperators.value.length > 0 ? String(allOperators.value.length) : '1,670'
)

const visibleOperators = computed(() => {
  const q = operatorSearchQuery.value.trim().toLowerCase()
  const list = allOperators.value
  if (!q) return list.slice(0, 80)
  const matches: GuiseOperatorEntry[] = []
  for (let i = 0; i < list.length && matches.length < 80; i += 1) {
    const op = list[i]
    if (
      op.name.toLowerCase().includes(q) ||
      op.plmn.includes(q) ||
      op.country.toLowerCase() === q ||
      op.country.toLowerCase().includes(q)
    ) {
      matches.push(op)
    }
  }
  return matches
})

const canApply = computed(() => {
  const hasPkg = targetPackage.value.trim().includes('.')
  const hasAny =
    Boolean(carrierName.value.trim()) ||
    Boolean(plmn.value.trim()) ||
    Boolean(countryIso.value.trim()) ||
    Boolean(timezoneVal.value.trim()) ||
    Boolean(localeVal.value.trim())
  return hasPkg && hasAny
})

const activeCarrierApps = computed(() => {
  const list: { package: string; summary: string }[] = []
  for (const app of configStore.apps) {
    const cp = app.custom_props
    if (!cp) continue
    const parts: string[] = []
    if (cp['gsm.operator.alpha']) parts.push(cp['gsm.operator.alpha'])
    if (cp['gsm.operator.numeric']) parts.push(cp['gsm.operator.numeric'])
    if (cp['gsm.operator.iso-country']) parts.push(cp['gsm.operator.iso-country'].toUpperCase())
    if (cp['persist.sys.timezone']) parts.push(cp['persist.sys.timezone'])
    if (cp['persist.sys.locale']) parts.push(cp['persist.sys.locale'])
    if (parts.length > 0) {
      list.push({ package: app.package, summary: parts.join(' · ') })
    }
  }
  return list
})

function resolveAppName(pkg: string): string {
  return appNameByPkg.value.get(pkg) || pkg
}

async function ensureOperatorsLoaded() {
  if (allOperators.value.length > 0 || loadingOperators.value) return
  loadingOperators.value = true
  try {
    allOperators.value = await loadGuiseOperators()
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  } finally {
    loadingOperators.value = false
  }
}

function handleOperatorSearch(query: string) {
  operatorSearchQuery.value = query
  void ensureOperatorsLoaded()
}

function onSelectOperator(key: string) {
  if (!key) return
  const [c, p] = key.split(':')
  const found = allOperators.value.find((op) => op.country === c && op.plmn === p)
  if (!found) return
  activePresetId.value = ''
  carrierName.value = found.name
  plmn.value = found.plmn
  countryIso.value = found.country
  const regionDefaults = COUNTRY_LOCALE_TZ[found.country.toLowerCase()]
  if (regionDefaults) {
    timezoneVal.value = regionDefaults.timezone
    localeVal.value = regionDefaults.locale
  }
}

function applyQuickPreset(preset: RegionQuickPreset) {
  activePresetId.value = preset.id
  selectedOperatorKey.value = ''
  carrierName.value = preset.carrierName
  plmn.value = preset.plmn
  countryIso.value = preset.country
  timezoneVal.value = preset.timezone
  localeVal.value = preset.locale
}

async function handleApplyCarrierRegion() {
  if (!canApply.value) return
  const pkg = targetPackage.value.trim()
  const newProps = buildRegionCarrierProps({
    carrierName: carrierName.value,
    plmn: plmn.value,
    countryIso: countryIso.value,
    timezone: timezoneVal.value,
    locale: localeVal.value,
  })
  const existing = configStore.apps.find((a) => a.package === pkg)
  const mergedCustom: CustomProps = {
    ...(existing?.custom_props || {}),
    ...newProps,
  }
  const nextApp: AppConfig = {
    ...(existing || { package: pkg }),
    package: pkg,
    custom_props: mergedCustom,
  }
  try {
    configStore.setApp(nextApp)
    await configStore.saveConfig()
    toast(t('identity.carrier.applied_toast', { pkg }))
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  }
}

async function handleClearCarrier(pkg: string) {
  const existing = configStore.apps.find((a) => a.package === pkg)
  if (!existing || !existing.custom_props) return
  const remaining: CustomProps = { ...existing.custom_props }
  for (const key of CARRIER_REGION_PROP_KEYS) {
    delete remaining[key]
  }
  const nextApp: AppConfig = { ...existing }
  if (Object.keys(remaining).length > 0) {
    nextApp.custom_props = remaining
  } else {
    delete nextApp.custom_props
  }
  // If app config has no other device fields besides package, remove the app entry cleanly
  const otherKeys = Object.keys(nextApp).filter((k) => k !== 'package')
  try {
    if (otherKeys.length === 0) {
      configStore.deleteApp(pkg)
    } else {
      configStore.setApp(nextApp)
    }
    await configStore.saveConfig()
    toast(t('identity.carrier.cleared_toast'))
  } catch (err) {
    toast(err instanceof Error ? err.message : t('common.failed'))
  }
}
</script>

<style scoped>
.section-card {
  padding: 1.25rem 1.375rem;
}

.section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}

.section-title-group {
  display: flex;
  align-items: center;
  gap: 0.875rem;
  min-width: 0;
}

.tonal-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 44px;
  height: 44px;
  border-radius: 14px;
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
  flex-shrink: 0;
}

.section-title {
  font-size: 1rem;
  font-weight: 600;
  color: var(--text);
}

.section-desc {
  font-size: 0.8125rem;
  color: var(--text-secondary);
  margin-top: 0.15rem;
  line-height: 1.45;
}

.quick-region-block {
  margin-top: 1rem;
  padding-top: 0.875rem;
  border-top: 1px solid var(--border);
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.preset-buttons {
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem;
}

.region-btn {
  min-height: 36px;
  padding: 0 0.85rem;
  border-radius: var(--radius-pill);
  border: 1px solid var(--border);
  background: var(--surface-muted);
  color: var(--text);
  font-size: 0.75rem;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
  transition:
    transform 150ms var(--md-ease-emphasized),
    background-color 150ms ease,
    border-color 150ms ease;
}

.region-btn.active {
  background: var(--md-primary-container);
  color: var(--md-on-primary-container);
  border-color: var(--md-primary);
}

.region-btn:active {
  transform: scale(0.96);
}

.carrier-editor {
  margin-top: 0.875rem;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.editor-grid {
  display: grid;
  grid-template-columns: 1fr;
  gap: 0.75rem;
}

@media (min-width: 720px) {
  .editor-grid {
    grid-template-columns: 1fr 1fr;
  }
  .editor-grid--four {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
}

.field-block {
  display: flex;
  flex-direction: column;
  gap: 0.35rem;
}

.field-label {
  font-size: 0.8125rem;
  font-weight: 600;
  color: var(--text-secondary);
}

.full-width {
  width: 100%;
}

.editor-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.625rem;
}

.editor-actions button:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.targets-list {
  margin-top: 1rem;
  padding-top: 0.875rem;
  border-top: 1px solid var(--border);
  display: flex;
  flex-direction: column;
  gap: 0.625rem;
}

.target-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 0.75rem 0.875rem;
  border-radius: var(--radius-md);
  background: var(--surface-muted);
}

.target-info {
  display: flex;
  flex-direction: column;
  min-width: 0;
  flex: 1;
}

.target-app-name {
  font-size: 0.9375rem;
  font-weight: 600;
  color: var(--text);
}

.target-meta {
  font-size: 0.75rem;
  color: var(--text-secondary);
  margin-top: 0.15rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.icon-only-btn {
  min-width: 44px;
  min-height: 44px;
  padding: 0;
}

.danger-btn {
  color: var(--danger);
}
</style>
