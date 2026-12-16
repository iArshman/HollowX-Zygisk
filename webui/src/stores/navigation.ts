import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { InstalledApp } from '../types'

export type PageName = 'status' | 'apps' | 'identity' | 'settings'

export const PAGE_ORDER: readonly PageName[] = ['status', 'apps', 'identity', 'settings']

interface OverlayEntry {
  id: number
  close: () => void
}

export const useNavigationStore = defineStore('navigation', () => {
  const currentPage = ref<PageName>('status')
  const editingApp = ref<InstalledApp | null>(null)
  const openHealthSheetTrigger = ref(0)
  const openGlobalSheetTrigger = ref(0)

  const overlayStack: OverlayEntry[] = []
  let nextOverlayId = 1
  let historyDepth = 0
  let suppressPopCount = 0
  let bridgeInitialized = false
  let unregisterAppConfigOverlay: (() => void) | null = null

  function initHistoryBridge() {
    if (bridgeInitialized || typeof window === 'undefined') return
    bridgeInitialized = true

    try {
      window.history.replaceState({ hxIndex: 0, page: 'status' }, '')
    } catch {
      // ignore sandboxed history errors
    }

    window.addEventListener('popstate', (event: PopStateEvent) => {
      if (suppressPopCount > 0) {
        suppressPopCount -= 1
        return
      }

      if (overlayStack.length > 0) {
        const top = overlayStack.pop()!
        historyDepth = Math.max(0, historyDepth - 1)
        top.close()
        return
      }

      const state = event.state as { hxIndex?: number; page?: PageName } | null
      historyDepth = typeof state?.hxIndex === 'number' ? Math.max(0, state.hxIndex) : 0
      const targetPage = state?.page && PAGE_ORDER.includes(state.page) ? state.page : 'status'
      currentPage.value = targetPage
    })
  }

  function registerOverlay(closeFn: () => void): () => void {
    const id = nextOverlayId++
    overlayStack.push({ id, close: closeFn })

    if (typeof window !== 'undefined') {
      historyDepth += 1
      try {
        window.history.pushState({ hxIndex: historyDepth, kind: 'overlay', id }, '')
      } catch {
        // ignore
      }
    }

    let cleaned = false
    return () => {
      if (cleaned) return
      cleaned = true

      const idx = overlayStack.findIndex((item) => item.id === id)
      if (idx !== -1) {
        // Closed directly via UI tap/Save/Escape (not via hardware popstate)
        overlayStack.splice(idx, 1)
        if (typeof window !== 'undefined' && historyDepth > 0) {
          historyDepth -= 1
          suppressPopCount += 1
          try {
            window.history.back()
          } catch {
            suppressPopCount = Math.max(0, suppressPopCount - 1)
          }
        }
      }
    }
  }

  function navigateTo(page: PageName) {
    if (unregisterAppConfigOverlay) {
      const unreg = unregisterAppConfigOverlay
      unregisterAppConfigOverlay = null
      unreg()
    }
    editingApp.value = null

    if (page === currentPage.value) return

    if (page === 'status') {
      currentPage.value = 'status'
      if (typeof window !== 'undefined' && historyDepth > 0) {
        const delta = historyDepth
        historyDepth = 0
        suppressPopCount += 1
        try {
          window.history.go(-delta)
        } catch {
          suppressPopCount = Math.max(0, suppressPopCount - 1)
        }
      }
      return
    }

    currentPage.value = page
    if (typeof window !== 'undefined') {
      historyDepth += 1
      try {
        window.history.pushState({ hxIndex: historyDepth, kind: 'tab', page }, '')
      } catch {
        // ignore
      }
    }
  }

  function openAppConfig(app: InstalledApp) {
    if (unregisterAppConfigOverlay) {
      const prev = unregisterAppConfigOverlay
      unregisterAppConfigOverlay = null
      prev()
    }
    editingApp.value = app
    unregisterAppConfigOverlay = registerOverlay(() => {
      unregisterAppConfigOverlay = null
      editingApp.value = null
    })
  }

  function closeAppConfig() {
    if (unregisterAppConfigOverlay) {
      const unreg = unregisterAppConfigOverlay
      unregisterAppConfigOverlay = null
      unreg()
    }
    editingApp.value = null
  }

  function requestHealthSheet() {
    openHealthSheetTrigger.value += 1
  }

  function requestGlobalSheet() {
    openGlobalSheetTrigger.value += 1
  }

  return {
    currentPage,
    editingApp,
    openHealthSheetTrigger,
    openGlobalSheetTrigger,
    initHistoryBridge,
    registerOverlay,
    navigateTo,
    openAppConfig,
    closeAppConfig,
    requestHealthSheet,
    requestGlobalSheet,
  }
})
