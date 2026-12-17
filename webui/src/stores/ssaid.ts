// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (c) 2025-2026 Seyud
// Device Faker: https://github.com/Seyud/device_faker

import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { execCommand, getModuleDir } from '../utils/ksu'
import { generateRandomSsaid, isValidSsaid } from '../utils/offlinePresets'

export interface SsaidTarget {
  package: string
  ssaid: string
}

export interface SsaidStatusPayload {
  enabled: boolean
  safeMode: boolean
  bootGuardEnabled: boolean
  bootGuardReady: boolean
  bootAttempts: number
  abxSupported: boolean
  targetCount: number
  appliedCount: number
  targets: SsaidTarget[]
}

const DEV_STORAGE_KEY = 'hollowx_ssaid_dev_state'

function getScriptPath(): string {
  return `${getModuleDir()}/common/ssaid.sh`
}

function isValidPkg(pkg: string): boolean {
  return /^[a-zA-Z0-9_]+(\.[a-zA-Z0-9_]+)+(@\d+)?$/.test(pkg.trim())
}

function shellArg(val: string): string {
  return `'${val.replace(/'/g, `'\\''`)}'`
}

function loadDevState(): SsaidStatusPayload {
  try {
    const raw = localStorage.getItem(DEV_STORAGE_KEY)
    if (raw) {
      return JSON.parse(raw) as SsaidStatusPayload
    }
  } catch {
    // ignore storage errors
  }
  return {
    enabled: true,
    safeMode: false,
    bootGuardEnabled: true,
    bootGuardReady: true,
    bootAttempts: 0,
    abxSupported: true,
    targetCount: 2,
    appliedCount: 2,
    targets: [
      { package: 'com.tencent.tmgp.sgame', ssaid: 'a4f9c2810b7e34d1' },
      { package: 'com.zhiliaoapp.musically', ssaid: '7c1e9053d284ab6f' },
    ],
  }
}

function saveDevState(state: SsaidStatusPayload) {
  try {
    localStorage.setItem(DEV_STORAGE_KEY, JSON.stringify(state))
  } catch {
    // ignore storage errors
  }
}

export const useSsaidStore = defineStore('ssaid', () => {
  const loaded = ref(false)
  const loading = ref(false)
  const pendingReboot = ref(false)
  const lastError = ref<string | null>(null)

  const enabled = ref(false)
  const safeMode = ref(false)
  const bootGuardEnabled = ref(true)
  const bootGuardReady = ref(false)
  const bootAttempts = ref(0)
  const abxSupported = ref(true)
  const appliedCount = ref(0)
  const targets = ref<SsaidTarget[]>([])

  const targetCount = computed(() => targets.value.length)

  function applyPayload(payload: SsaidStatusPayload) {
    enabled.value = Boolean(payload.enabled)
    safeMode.value = Boolean(payload.safeMode)
    bootGuardEnabled.value = Boolean(payload.bootGuardEnabled)
    bootGuardReady.value = Boolean(payload.bootGuardReady)
    bootAttempts.value = Number(payload.bootAttempts || 0)
    abxSupported.value = Boolean(payload.abxSupported)
    appliedCount.value = Number(payload.appliedCount || 0)
    targets.value = Array.isArray(payload.targets) ? payload.targets : []
  }

  function snapshotDev(): SsaidStatusPayload {
    return {
      enabled: enabled.value,
      safeMode: safeMode.value,
      bootGuardEnabled: bootGuardEnabled.value,
      bootGuardReady: bootGuardReady.value,
      bootAttempts: bootAttempts.value,
      abxSupported: abxSupported.value,
      targetCount: targets.value.length,
      appliedCount: appliedCount.value,
      targets: targets.value,
    }
  }

  async function refresh() {
    if (loading.value) return
    loading.value = true
    lastError.value = null
    try {
      if (import.meta.env?.DEV) {
        applyPayload(loadDevState())
        loaded.value = true
        return
      }
      const out = await execCommand(`sh ${shellArg(getScriptPath())} status`)
      const parsed = JSON.parse(out.trim()) as SsaidStatusPayload
      applyPayload(parsed)
      loaded.value = true
    } catch (err) {
      lastError.value = err instanceof Error ? err.message : String(err)
      loaded.value = true
    } finally {
      loading.value = false
    }
  }

  async function setEnabled(next: boolean) {
    if (import.meta.env?.DEV) {
      enabled.value = next
      pendingReboot.value = true
      saveDevState(snapshotDev())
      return
    }
    await execCommand(`sh ${shellArg(getScriptPath())} toggle ${next ? '1' : '0'}`)
    enabled.value = next
    pendingReboot.value = true
  }

  async function setTarget(pkg: string, ssaidHex: string) {
    const cleanPkg = pkg.trim()
    const cleanHex = ssaidHex.trim().toLowerCase()
    if (!isValidPkg(cleanPkg)) {
      throw new Error('Invalid package name')
    }
    if (!isValidSsaid(cleanHex)) {
      throw new Error('Android ID (SSAID) must be 16 hex characters')
    }
    if (import.meta.env?.DEV) {
      const nextList = targets.value.filter((t) => t.package !== cleanPkg)
      nextList.unshift({ package: cleanPkg, ssaid: cleanHex })
      targets.value = nextList
      enabled.value = true
      pendingReboot.value = true
      saveDevState(snapshotDev())
      return
    }
    await execCommand(
      `sh ${shellArg(getScriptPath())} set ${shellArg(cleanPkg)} ${shellArg(cleanHex)}`
    )
    const nextList = targets.value.filter((t) => t.package !== cleanPkg)
    nextList.unshift({ package: cleanPkg, ssaid: cleanHex })
    targets.value = nextList
    enabled.value = true
    pendingReboot.value = true
  }

  async function removeTarget(pkg: string) {
    const cleanPkg = pkg.trim()
    if (!isValidPkg(cleanPkg)) return
    if (import.meta.env?.DEV) {
      targets.value = targets.value.filter((t) => t.package !== cleanPkg)
      if (targets.value.length === 0) enabled.value = false
      pendingReboot.value = true
      saveDevState(snapshotDev())
      return
    }
    await execCommand(`sh ${shellArg(getScriptPath())} remove ${shellArg(cleanPkg)}`)
    targets.value = targets.value.filter((t) => t.package !== cleanPkg)
    if (targets.value.length === 0) enabled.value = false
    pendingReboot.value = true
  }

  async function randomizeTarget(pkg: string) {
    const fresh = generateRandomSsaid()
    await setTarget(pkg, fresh)
    return fresh
  }

  async function setBootGuard(next: boolean) {
    if (import.meta.env?.DEV) {
      bootGuardEnabled.value = next
      saveDevState(snapshotDev())
      return
    }
    await execCommand(`sh ${shellArg(getScriptPath())} toggle-boot-guard ${next ? '1' : '0'}`)
    bootGuardEnabled.value = next
  }

  async function clearSafeMode() {
    if (import.meta.env?.DEV) {
      safeMode.value = false
      bootAttempts.value = 0
      saveDevState(snapshotDev())
      return
    }
    await execCommand(`sh ${shellArg(getScriptPath())} clear-safe-mode`)
    safeMode.value = false
    bootAttempts.value = 0
  }

  async function restoreAll() {
    if (import.meta.env?.DEV) {
      appliedCount.value = 0
      enabled.value = false
      pendingReboot.value = true
      saveDevState(snapshotDev())
      return
    }
    await execCommand(`sh ${shellArg(getScriptPath())} restore-all`)
    await execCommand(`sh ${shellArg(getScriptPath())} toggle 0`)
    enabled.value = false
    appliedCount.value = 0
    pendingReboot.value = true
  }

  async function readLiveSsaid(pkg: string): Promise<string> {
    const cleanPkg = pkg.trim()
    if (!isValidPkg(cleanPkg)) return ''
    if (import.meta.env?.DEV) {
      const existing = targets.value.find((t) => t.package === cleanPkg)
      return existing ? existing.ssaid : '3b9f14e2a8c06712'
    }
    try {
      const out = await execCommand(
        `sh ${shellArg(getScriptPath())} read-current ${shellArg(cleanPkg)}`
      )
      return out.trim()
    } catch {
      return ''
    }
  }

  return {
    loaded,
    loading,
    pendingReboot,
    lastError,
    enabled,
    safeMode,
    bootGuardEnabled,
    bootGuardReady,
    bootAttempts,
    abxSupported,
    appliedCount,
    targets,
    targetCount,
    refresh,
    setEnabled,
    setTarget,
    removeTarget,
    randomizeTarget,
    setBootGuard,
    clearSafeMode,
    restoreAll,
    readLiveSsaid,
  }
})
