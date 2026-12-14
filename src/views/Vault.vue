<template>
  <div>
    <div class="page-header">
      <div>
        <h2 class="page-title">Vault</h2>
        <div class="page-sub">{{ entries.length }} entries</div>
      </div>
      <button class="btn btn-primary" @click="add">＋ Add password</button>
    </div>

    <div class="toolbar">
      <div class="search-wrap">
        <span class="ico">🔍</span>
        <input class="input" v-model="query" placeholder="Search title, domain, username, notes…" @input="onSearch" />
      </div>
      <select v-model="sortKey" @change="reload" title="sort by">
        <option value="updated_at">Updated</option>
        <option value="created_at">Created</option>
        <option value="title">Title</option>
        <option value="domain">Domain</option>
        <option value="category">Category</option>
        <option value="favorite">Favorite</option>
      </select>
      <select v-model="sortDir" @change="reload" title="direction">
        <option value="desc">Desc</option>
        <option value="asc">Asc</option>
      </select>
      <select v-model="catFilter" @change="reload" title="category">
        <option value="">All categories</option>
        <option value="login">Login</option>
        <option value="2fa">2FA</option>
        <option value="note">Note</option>
        <option value="card">Card</option>
        <option value="identity">Identity</option>
      </select>
      <select v-model="domainFilter" @change="reload" title="domain">
        <option value="">All domains</option>
        <option v-for="d in domains" :key="d.id" :value="d.id">{{ d.name }}</option>
      </select>
    </div>

    <div v-if="loading">
      <div class="skeleton" v-for="i in 6" :key="'sk' + i" :style="{ '--i': i, opacity: 1 - i * 0.08 }"></div>
    </div>

    <div v-else-if="entries.length === 0" class="empty-state glass">
      <div class="big">✦</div>
      No entries match. Click <b>Add password</b> to create one.
    </div>

    <TransitionGroup v-else tag="div" name="list">
      <div
        v-for="(e, i) in entries"
        :key="e.id"
        class="entry-row"
        :style="{ '--i': i > 14 ? 14 : i }"
      >
        <div class="avatar" :style="avatarStyle(e)" @click="edit(e)">{{ initials(e) }}</div>
        <div @click="edit(e)" style="min-width:0">
          <div class="entry-title">
            {{ e.title }}
            <span v-if="e.favorite" class="fav-star">★</span>
          </div>
          <div class="entry-sub">
            <span v-if="e.username">{{ e.username }}</span>
            <span v-else-if="domainName(e)" class="dim">{{ domainName(e) }}</span>
            <span v-else class="dim">—</span>
            <span v-if="e.totp_secret" class="tag" style="margin-left:8px">2FA</span>
          </div>
        </div>
        <span class="pill" :class="'cat-' + e.category">{{ catLabel(e.category) }}</span>
        <div class="row row-actions" style="gap:4px">
          <button class="btn-icon" title="copy username" v-if="e.username" @click="copy(e.username, 'username')">👤</button>
          <button class="btn-icon" title="copy password" v-if="e.password" @click="copy(e.password, 'password')">🔑</button>
          <button class="btn-icon" :title="e.favorite ? 'unfavorite' : 'favorite'" @click="fav(e)">{{ e.favorite ? '★' : '☆' }}</button>
          <button class="btn-icon" title="edit" @click="edit(e)">✎</button>
          <button class="btn-icon" title="delete" @click="del(e)">🗑</button>
        </div>
      </div>
    </TransitionGroup>

    <Transition name="backdrop">
      <EntryEditor
        v-if="editor"
        :entry="editor.entry"
        :domains="domains"
        @close="editor = null"
        @saved="onSaved"
      />
    </Transition>
  </div>
</template>

<script setup>
import { ref, onMounted, onBeforeUnmount } from 'vue'
import { api } from '../api.js'
import { toast } from '../store.js'
import EntryEditor from './EntryEditor.vue'

const entries = ref([])
const domains = ref([])
const loading = ref(true)
const query = ref('')
const sortKey = ref('updated_at')
const sortDir = ref('desc')
const catFilter = ref('')
const domainFilter = ref('')
const editor = ref(null)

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
function initials(e) { const t = (e.title || '?').trim(); return t ? t[0].toUpperCase() : '?' }
function catLabel(c) { return { login:'Login', twofa:'2FA', note:'Note', card:'Card', identity:'Identity' }[c] || c }
function domainName(e) { if (!e.domain_id) return ''; const d = domains.value.find((x) => x.id === e.domain_id); return d ? d.name : '' }

let searchTimer = null
function onSearch() {
  clearTimeout(searchTimer)
  searchTimer = setTimeout(reload, 200)
}

async function reload() {
  loading.value = true
  try {
    if (domains.value.length === 0) domains.value = await api.listDomains()
    if (query.value.trim()) {
      entries.value = await api.searchEntries(query.value.trim())
    } else {
      entries.value = await api.listEntries({
        sort: sortKey.value,
        dir: sortDir.value,
        category: catFilter.value || null,
        domainId: domainFilter.value || null
      })
    }
  } catch (e) {
    toast('Load failed: ' + e, 'err')
    entries.value = []
  } finally {
    loading.value = false
  }
}

function add() { editor.value = { entry: null } }
function edit(e) { editor.value = { entry: e } }

async function onSaved() {
  editor.value = null
  await reload()
}

async function copy(text, label) {
  try {
    await navigator.clipboard.writeText(text)
    toast(label + ' copied — clipboard clears in 20s', 'ok')
    setTimeout(() => navigator.clipboard.writeText('').catch(() => {}), 20000)
  } catch (e) { toast('Copy failed', 'err') }
}

async function fav(e) {
  try { await api.toggleFavorite(e.id); e.favorite = !e.favorite }
  catch (err) { toast('Failed', 'err') }
}

async function del(e) {
  if (!confirm(`Delete "${e.title}"? This cannot be undone.`)) return
  try { await api.deleteEntry(e.id); toast('Entry deleted', 'ok'); await reload() }
  catch (err) { toast('Delete failed: ' + err, 'err') }
}

async function onEditEvent(ev) {
  const detail = ev.detail || {}
  if (detail.title) {
    edit(detail)
  } else if (detail.id) {
    try {
      const full = await api.getEntry(detail.id)
      edit(full)
    } catch (e) {
      toast('Could not open entry: ' + e, 'err')
    }
  }
}
onMounted(() => {
  reload()
  window.addEventListener('nebula:edit-entry', onEditEvent)
})
onBeforeUnmount(() => window.removeEventListener('nebula:edit-entry', onEditEvent))
</script>
