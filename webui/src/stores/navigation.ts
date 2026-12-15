import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { InstalledApp } from '../types'

export type PageName = 'status' | 'apps' | 'identity' | 'settings'

export const PAGE_ORDER: readonly PageName[] = ['status', 'apps', 'identity', 'settings']

export const useNavigationStore = defineStore('navigation', () => {
  const currentPage = ref<PageName>('status')
  const editingApp = ref<InstalledApp | null>(null)
  const openHealthSheetTrigger = ref(0)
  const openGlobalSheetTrigger = ref(0)

  function navigateTo(page: PageName) {
    editingApp.value = null
    currentPage.value = page
  }

  function openAppConfig(app: InstalledApp) {
    editingApp.value = app
  }

  function closeAppConfig() {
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
    navigateTo,
    openAppConfig,
    closeAppConfig,
    requestHealthSheet,
    requestGlobalSheet,
  }
})
