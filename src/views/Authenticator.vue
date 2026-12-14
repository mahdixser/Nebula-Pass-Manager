<template>
  <div>
    <div class="page-header">
      <div>
        <h2 class="page-title">Authenticator</h2>
        <div class="page-sub">Live 2FA codes for your time-based secrets</div>
      </div>
      <button class="btn btn-primary" @click="goAdd">＋ Add 2FA entry</button>
    </div>

    <div v-if="loading">
      <div class="grid cards-grid">
        <div class="skeleton card-skel" v-for="i in 3" :key="'sk' + i"></div>
      </div>
    </div>

    <div v-else-if="items.length === 0" class="empty-state glass">
      <div class="big">⊙</div>
      No 2FA entries yet. Add an entry with category <b>2FA</b> and a TOTP secret,
      or paste an <span class="mono">otpauth://</span> URI.
    </div>

    <TransitionGroup v-else tag="div" name="list" class="cards-grid grid">
      <div v-for="(it, i) in items" :key="it.id" class="card" :style="{ '--i': i > 11 ? 11 : i }">
        <div class="row" style="justify-content:space-between">
          <div class="avatar">{{ initials(it.title) }}</div>
          <div class="row" style="gap:4px">
            <button class="btn-icon" title="copy code" @click="copy(it.code)">⧉</button>
            <button class="btn-icon" title="edit" @click="edit(it.id)">✎</button>
            <button class="btn-icon" title="delete" @click="del(it)">🗑</button>
          </div>
        </div>
        <div style="font-weight:700; margin-top:10px">{{ it.title }}</div>
        <div class="dim" style="font-size:12px">{{ it.username || it.issuer || '—' }}</div>

        <div class="row" style="margin-top:14px; align-items:center">
          <Transition name="flip" mode="out-in">
            <div class="totp-code" :key="it.code">{{ it.code }}</div>
          </Transition>
          <span class="spacer"></span>
          <svg width="38" height="38" viewBox="0 0 38 38" class="totp-ring">
            <circle cx="19" cy="19" r="15" fill="none" stroke="rgba(255,255,255,0.1)" stroke-width="3"/>
            <circle cx="19" cy="19" r="15" fill="none" :stroke="ringColor(it)" stroke-width="3"
              :stroke-dasharray="circ" :stroke-dashoffset="dash(it)" stroke-linecap="round"/>
          </svg>
        </div>
        <div class="dim" style="font-size:11px; margin-top:6px">refreshes in {{ it.remaining }}s</div>
      </div>
    </TransitionGroup>
  </div>
</template>

<script setup>
import { ref, onMounted, onBeforeUnmount } from 'vue'
import { api } from '../api.js'
import { setView, toast } from '../store.js'

const items = ref([])
const loading = ref(true)
let timer = null
const R = 15
const circ = 2 * Math.PI * R

function initials(t) { return (t || '?').trim()[0]?.toUpperCase() || '?' }
function ringColor(it) { return it.remaining <= 5 ? 'var(--bad)' : 'var(--accent-2)' }
function dash(it) {
  const p = it.remaining / (it.period || 30)
  return circ * (1 - p)
}

async function load() {
  loading.value = true
  try {
    const all = await api.listEntries({ sort: 'title', dir: 'asc', category: '2fa' })
    const withTotp = all.filter((e) => e.totp_secret)
    items.value = []
    for (const e of withTotp) {
      try {
        const info = await api.totpForEntry(e.id)
        items.value.push({ ...e, code: info.code, remaining: info.seconds_remaining, period: info.period })
      } catch (err) {
        items.value.push({ ...e, code: '------', remaining: 0, period: 30 })
      }
    }
  } catch (e) { toast('Load failed: ' + e, 'err') }
  finally { loading.value = false }
}

async function tick() {
  for (const it of items.value) {
    it.remaining--
    if (it.remaining <= 0) {
      try {
        const info = await api.totpForEntry(it.id)
        it.code = info.code; it.remaining = info.seconds_remaining; it.period = info.period
      } catch (e) {}
    }
  }
}

function goAdd() {
  setView('vault')
  setTimeout(() => window.dispatchEvent(new CustomEvent('nebula:new-2fa')), 60)
}
function edit(id) {
  setView('vault')
  setTimeout(() => window.dispatchEvent(new CustomEvent('nebula:edit-entry', { detail: { id } })), 60)
}
async function del(e) {
  if (!confirm(`Delete "${e.title}"?`)) return
  try { await api.deleteEntry(e.id); toast('Deleted', 'ok'); await load() }
  catch (err) { toast('Delete failed: ' + err, 'err') }
}
async function copy(code) {
  try { await navigator.clipboard.writeText(code); toast('Code copied', 'ok') }
  catch (e) { toast('Copy failed', 'err') }
}

onMounted(() => { load(); timer = setInterval(tick, 1000) })
onBeforeUnmount(() => clearInterval(timer))
</script>
