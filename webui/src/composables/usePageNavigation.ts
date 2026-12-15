import { ref, computed, watch } from 'vue'
import { PAGE_ORDER, type PageName, useNavigationStore } from '../stores/navigation'

export function usePageNavigation() {
  const navStore = useNavigationStore()
  const activeTab = ref<PageName>(navStore.currentPage)
  const visitedTabs = ref<Set<PageName>>(new Set([navStore.currentPage]))

  const currentIndex = computed(() => PAGE_ORDER.indexOf(activeTab.value))

  watch(
    () => navStore.currentPage,
    (next) => {
      if (next !== activeTab.value) {
        activeTab.value = next
        visitedTabs.value.add(next)
      }
    }
  )

  function switchTab(page: PageName) {
    if (activeTab.value === page) return
    activeTab.value = page
    visitedTabs.value.add(page)
    navStore.navigateTo(page)
  }

  return {
    activeTab,
    visitedTabs,
    currentIndex,
    switchTab,
    pages: PAGE_ORDER,
  }
}
