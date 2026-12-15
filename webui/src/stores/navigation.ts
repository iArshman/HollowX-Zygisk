import { defineStore } from 'pinia'
import { ref } from 'vue'

export type PageName = 'home' | 'apps' | 'profiles' | 'settings'

export const PAGE_ORDER: readonly PageName[] = ['home', 'apps', 'profiles', 'settings']

export const useNavigationStore = defineStore('navigation', () => {
  const currentPage = ref<PageName>('home')
  const editingPackage = ref<string | null>(null)
  const openGlobalModalTrigger = ref(0)

  function navigateTo(page: PageName) {
    currentPage.value = page
  }

  function openAppEditor(packageName: string) {
    editingPackage.value = packageName
    currentPage.value = 'apps'
  }

  function consumeEditingPackage(): string | null {
    const pkg = editingPackage.value
    editingPackage.value = null
    return pkg
  }

  function requestOpenGlobal() {
    openGlobalModalTrigger.value += 1
  }

  return {
    currentPage,
    editingPackage,
    openGlobalModalTrigger,
    navigateTo,
    openAppEditor,
    consumeEditingPackage,
    requestOpenGlobal,
  }
})
