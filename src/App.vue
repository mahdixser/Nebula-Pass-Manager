<template>
  <Starfield />

  <div id="bg-image" :class="{ 'has-bg': !!prefs.customBg }" :style="bgStyle"></div>

  <Transition name="fade" mode="out-in">
    <Unlock v-if="!store.unlocked" key="unlock" @unlocked="onUnlocked" />
    <div v-else key="shell" class="app-shell">
      <aside class="sidebar">
        <div class="brand">
          <div class="brand-logo"></div>
          <div>
            <div class="brand-title">Nebula Pass</div>
            <div class="brand-sub">Local vault</div>
          </div>
        </div>

        <div class="nav-list" ref="navList">
          <div class="nav-ind" :style="indStyle" v-show="indReady"></div>
          <div
            v-for="n in nav"
            :key="n.view"
            :ref="(el) => (itemEls[n.view] = el)"
            class="nav-item"
            :class="{ active: store.view === n.view }"
            @click="go(n.view)"
          >
            <span class="ico" v-html="n.icon"></span>
            <span>{{ n.label }}</span>
          </div>
        </div>

        <div class="nav-spacer"></div>

        <div class="nav-user">
          Signed in as<br />
          <b>{{ store.username || '—' }}</b>
        </div>
        <button class="btn btn-ghost" style="justify-content:center" @click="lock">
          ⏻ Lock vault
        </button>
      </aside>

      <main class="main">
        <Transition name="page" mode="out-in">
          <component :is="currentView" :key="store.view" />
        </Transition>
      </main>
    </div>
  </Transition>

  <TransitionGroup name="toast" tag="div" class="toasts">
    <div
      v-for="t in store.toasts"
      :key="t.id"
      class="toast"
      :class="t.kind"
      @click="dismissToast(t.id)"
    >
      {{ t.message }}
    </div>
  </TransitionGroup>
</template>

<script setup>
import { computed, onMounted, onBeforeUnmount, ref, reactive, watch, nextTick } from 'vue'
import { store, dismissToast, setView, refreshUnlockState } from './store.js'
import { prefs } from './personalize.js'
import { api } from './api.js'
import Starfield from './components/Starfield.vue'
import Unlock from './views/Unlock.vue'
import Dashboard from './views/Dashboard.vue'
import Vault from './views/Vault.vue'
import Domains from './views/Domains.vue'
import Authenticator from './views/Authenticator.vue'
import Backups from './views/Backups.vue'
import Settings from './views/Settings.vue'

const nav = [
  { view: 'dashboard', label: 'Dashboard', icon: '◆' },
  { view: 'vault', label: 'Vault', icon: '❖' },
  { view: 'domains', label: 'Domains', icon: '⌬' },
  { view: 'authenticator', label: 'Authenticator', icon: '⊙' },
  { view: 'backups', label: 'Backups', icon: '⇅' },
  { view: 'settings', label: 'Settings', icon: '⚙' }
]

const views = { dashboard: Dashboard, vault: Vault, domains: Domains, authenticator: Authenticator, backups: Backups, settings: Settings }
const currentView = computed(() => views[store.view] || Dashboard)
const bgStyle = computed(() => prefs.customBg ? { backgroundImage: `url("${prefs.customBg}")` } : {})

const navList = ref(null)
const itemEls = reactive({})
const indStyle = reactive({ transform: 'translateY(0px)', height: '0px', opacity: 0 })
const indReady = ref(false)

function moveInd() {
  const el = itemEls[store.view]
  if (!el || !navList.value) { indReady.value = false; return }
  indStyle.transform = `translateY(${el.offsetTop}px)`
  indStyle.height = el.offsetHeight + 'px'
  indStyle.opacity = 1
  indReady.value = true
}

watch(() => store.view, () => nextTick(moveInd))

function go(v) { setView(v) }

async function onUnlocked() {
  store.unlocked = true
  store.username = (await api.currentUsername()) || ''
  setView('dashboard')
  nextTick(() => setTimeout(moveInd, 120))
}

async function lock() {
  await api.lock()
  store.unlocked = false
  store.username = ''
  setView('unlock')
}

onMounted(() => {
  refreshUnlockState()
  nextTick(() => setTimeout(moveInd, 150))
  window.addEventListener('resize', moveInd)
})
onBeforeUnmount(() => window.removeEventListener('resize', moveInd))
</script>
