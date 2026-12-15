import { computed } from 'vue'
import { PAGE_ORDER, type PageName, useNavigationStore } from '../stores/navigation'

export function usePageNavigation() {
  const navStore = useNavigationStore()
  const activeTab = computed(() => navStore.currentPage)

  function switchTab(page: PageName) {
    navStore.navigateTo(page)
  }

  return {
    activeTab,
    switchTab,
    pages: PAGE_ORDER,
  }
}
