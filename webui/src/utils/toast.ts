import { ref } from 'vue'
import { toast as ksuToast } from 'kernelsu-alt'

export type ToastTone = 'default' | 'success' | 'error'

export interface ToastMessage {
  id: number
  text: string
  tone: ToastTone
}

export const activeToast = ref<ToastMessage | null>(null)

let timer: ReturnType<typeof setTimeout> | null = null
let seq = 0

export function showToast(text: string, tone: ToastTone = 'default', duration = 2400) {
  seq += 1
  activeToast.value = { id: seq, text, tone }
  if (timer) clearTimeout(timer)
  timer = setTimeout(() => {
    activeToast.value = null
    timer = null
  }, duration)

  if (!import.meta.env?.DEV) {
    try {
      ksuToast(text)
    } catch {
      // ignore if outside KSU host
    }
  }
}

export function dismissToast() {
  if (timer) {
    clearTimeout(timer)
    timer = null
  }
  activeToast.value = null
}
