import { reactive } from 'vue'
import { api } from './api.js'

export const store = reactive({
  unlocked: false,
  username: '',
  view: 'unlock', 
  toasts: [],
  busy: false
})

let toastId = 0

export function toast(message, kind = 'info', timeout = 3200) {
  const id = ++toastId
  store.toasts.push({ id, message, kind })
  if (timeout > 0) {
    setTimeout(() => dismissToast(id), timeout)
  }
  return id
}

export function dismissToast(id) {
  const i = store.toasts.findIndex((t) => t.id === id)
  if (i >= 0) store.toasts.splice(i, 1)
}

export function setView(view) {
  store.view = view
}

export async function refreshUnlockState() {
  try {
    store.unlocked = await api.isUnlocked()
    if (store.unlocked) {
      store.username = (await api.currentUsername()) || ''
      if (store.view === 'unlock') store.view = 'dashboard'
    } else {
      store.view = 'unlock'
    }
  } catch (e) {
    store.unlocked = false
    store.view = 'unlock'
  }
}
