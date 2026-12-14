<template>
  <div>
    <div class="page-header">
      <div>
        <h2 class="page-title">Dashboard</h2>
        <div class="page-sub">Welcome back, {{ store.username }}.</div>
      </div>
      <button class="btn btn-primary" @click="goVault">＋ Add password</button>
    </div>

    <div class="grid stats-grid" v-if="stats">
      <div v-for="(s, i) in statCards" :key="s.label" class="card stat stagger" :style="{ '--i': i }">
        <div class="label">{{ s.label }}</div>
        <div class="value" v-if="s.special" :style="{background:'none','-webkit-background-clip':'unset',color: s.value ? 'var(--bad)':'var(--good)'}">{{ s.value }}</div>
        <div class="value" v-else>{{ s.value }}</div>
      </div>
    </div>

    <div class="page-header" style="margin-top:30px">
      <h3 style="margin:0">Recently updated</h3>
      <button class="btn btn-ghost" @click="reload">↻ Refresh</button>
    </div>

    <div v-if="recent.length === 0" class="empty-state glass" style="margin-top:14px">
      <div class="big">✦</div>
      Your vault is empty. Click <b>Add password</b> to store your first secret.
    </div>

    <TransitionGroup v-else tag="div" name="list" style="margin-top:14px">
      <div
        v-for="(e, i) in recent"
        :key="e.id"
        class="entry-row"
        :style="{ '--i': i }"
        @click="open(e)"
      >
        <div class="avatar" :style="avatarStyle(e)">{{ initials(e) }}</div>
        <div>
          <div class="entry-title">{{ e.title }} <span v-if="e.favorite" class="fav-star">★</span></div>
          <div class="entry-sub">{{ e.username || e.domain_id || '—' }}</div>
        </div>
        <span class="pill" :class="'cat-' + e.category">{{ catLabel(e.category) }}</span>
        <span class="dim" style="font-size:12px">{{ relTime(e.updated_at) }}</span>
      </div>
    </TransitionGroup>
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { api } from '../api.js'
import { store, setView, toast } from '../store.js'
import { tween } from '../personalize.js'

const stats = ref(null)
const recent = ref([])
const shown = ref({ total: 0, domains: 0, twofa: 0, favorites: 0, weak: 0 })

const statCards = computed(() => stats.value ? [
  { label: 'Total entries', value: shown.value.total },
  { label: 'Domains', value: shown.value.domains },
  { label: '2FA codes', value: shown.value.twofa },
  { label: 'Favorites', value: shown.value.favorites },
  { label: 'Weak passwords', value: shown.value.weak, special: true }
] : [])

const palette = [
  'linear-gradient(135deg,#a78bfa,#f472b6)',
  'linear-gradient(135deg,#38bdf8,#a78bfa)',
  'linear-gradient(135deg,#f472b6,#fbbf24)',
  'linear-gradient(135deg,#34d399,#38bdf8)',
  'linear-gradient(135deg,#fb7185,#a78bfa)'
]

function avatarStyle(e) {
  const h = [...(e.title || e.id)].reduce((a, c) => a + c.charCodeAt(0), 0)
  return { background: palette[h % palette.length] }
}
function initials(e) {
  const t = (e.title || '?').trim()
  return t ? t[0].toUpperCase() : '?'
}
function catLabel(c) {
  return { login: 'Login', twofa: '2FA', note: 'Note', card: 'Card', identity: 'Identity' }[c] || c
}
function relTime(iso) {
  const d = new Date(iso); const s = (Date.now() - d.getTime()) / 1000
  if (s < 60) return 'just now'
  if (s < 3600) return Math.floor(s / 60) + 'm ago'
  if (s < 86400) return Math.floor(s / 3600) + 'h ago'
  if (s < 2592000) return Math.floor(s / 86400) + 'd ago'
  return d.toLocaleDateString()
}
function goVault() { setView('vault') }

function animateStats(s) {
  tween({ get value() { return shown.value.total }, set value(v) { shown.value.total = v } }, s.total_entries)
  tween({ get value() { return shown.value.domains }, set value(v) { shown.value.domains = v } }, s.total_domains)
  tween({ get value() { return shown.value.twofa }, set value(v) { shown.value.twofa = v } }, s.two_fa_count)
  tween({ get value() { return shown.value.favorites }, set value(v) { shown.value.favorites = v } }, s.favorites)
  shown.value.weak = s.weak_passwords
}

async function open(e) {
  setView('vault')
  setTimeout(() => window.dispatchEvent(new CustomEvent('nebula:edit-entry', { detail: e.id })), 60)
}

async function reload() {
  try {
    stats.value = await api.vaultStats()
    animateStats(stats.value)
    recent.value = await api.listEntries({ sort: 'updated_at', dir: 'desc' })
    recent.value = recent.value.slice(0, 6)
  } catch (e) {
    toast('Failed to load: ' + e, 'err')
  }
}

onMounted(reload)
</script>
