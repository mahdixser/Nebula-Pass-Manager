<template>
  <div>
    <div class="page-header">
      <div>
        <h2 class="page-title">Domains</h2>
        <div class="page-sub">Group entries by website / service</div>
      </div>
      <button class="btn btn-primary" @click="openAdd">＋ Add domain</button>
    </div>

    <div v-if="loading">
      <div class="grid cards-grid">
        <div class="skeleton card-skel" v-for="i in 3" :key="'sk' + i"></div>
      </div>
    </div>

    <div v-else-if="domains.length === 0" class="empty-state glass">
      <div class="big">⌬</div>
      No domains yet. Group your logins by site (e.g. github.com) to keep them tidy.
    </div>

    <TransitionGroup v-else tag="div" name="list" class="cards-grid grid">
      <div v-for="(d, i) in domains" :key="d.id" class="card" :style="{ '--i': i > 11 ? 11 : i }">
        <div class="row" style="justify-content:space-between">
          <div class="avatar" :style="{ background: d.color || 'linear-gradient(135deg,#a78bfa,#38bdf8)' }">{{ initials(d.name) }}</div>
          <div class="row" style="gap:4px">
            <button class="btn-icon" title="open site" v-if="d.url" @click="openUrl(d.url)">↗</button>
            <button class="btn-icon" title="edit" @click="openEdit(d)">✎</button>
            <button class="btn-icon" title="delete" @click="del(d)">🗑</button>
          </div>
        </div>
        <div style="font-weight:700; margin-top:12px">{{ d.name }}</div>
        <div class="dim" style="font-size:12px">{{ d.url || '—' }}</div>
        <div style="margin-top:10px">
          <span class="pill">{{ countFor(d.id) }} entries</span>
        </div>
      </div>
    </TransitionGroup>

    <Transition name="backdrop">
      <div v-if="editor" class="modal-backdrop" @click.self="editor = null">
        <div class="modal glass-strong">
          <div class="modal-head">
            <h3>{{ editing ? 'Edit domain' : 'New domain' }}</h3>
            <button class="btn-icon" @click="editor = null">✕</button>
          </div>
          <div class="field">
            <label>Name</label>
            <input class="input" v-model="form.name" placeholder="github.com" />
          </div>
          <div class="field">
            <label>URL <span class="muted">(optional)</span></label>
            <input class="input" v-model="form.url" placeholder="https://github.com" />
          </div>
          <div class="field">
            <label>Color</label>
            <div class="row row-wrap">
              <button v-for="(c, ci) in colors" :key="c" type="button"
                class="color-swatch" :class="{ active: form.color === c }" :style="{ background: c }"
                @click="form.color = c"></button>
            </div>
          </div>
          <div class="row" style="justify-content:flex-end; gap:10px">
            <button class="btn" @click="editor = null">Cancel</button>
            <button class="btn btn-primary" :disabled="!form.name.trim() || busy" @click="save">
              {{ busy ? 'Saving…' : (editing ? 'Save' : 'Add') }}
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </div>
</template>

<script setup>
import { ref, reactive, onMounted } from 'vue'
import { api } from '../api.js'
import { toast } from '../store.js'

const domains = ref([])
const counts = ref({})
const editor = ref(false)
const editing = ref(null)
const busy = ref(false)
const loading = ref(true)
const colors = [
  'linear-gradient(135deg,#a78bfa,#f472b6)',
  'linear-gradient(135deg,#38bdf8,#a78bfa)',
  'linear-gradient(135deg,#f472b6,#fbbf24)',
  'linear-gradient(135deg,#34d399,#38bdf8)',
  'linear-gradient(135deg,#fb7185,#a78bfa)',
  'linear-gradient(135deg,#fbbf24,#fb7185)'
]

const form = reactive({ name: '', url: '', color: colors[0] })

function initials(n) { const t = (n || '?').trim(); return t ? t[0].toUpperCase() : '?' }
function countFor(id) { return counts.value[id] || 0 }

function openAdd() { Object.assign(form, { name:'', url:'', color: colors[0] }); editing.value = null; editor.value = true }
function openEdit(d) { Object.assign(form, { name:d.name, url:d.url||'', color:d.color||colors[0] }); editing.value = d; editor.value = true }

async function loadCounts() {
  const all = await api.listEntries({ sort: 'created_at', dir: 'asc' })
  const c = {}
  for (const e of all) { if (e.domain_id) c[e.domain_id] = (c[e.domain_id] || 0) + 1 }
  counts.value = c
}

async function reload() {
  loading.value = true
  try {
    domains.value = await api.listDomains()
    await loadCounts()
  } catch (e) { toast('Load failed: ' + e, 'err') }
  finally { loading.value = false }
}

async function save() {
  busy.value = true
  try {
    const input = { name: form.name.trim(), url: form.url || null, color: form.color, icon: null }
    if (editing.value) await api.updateDomain(editing.value.id, input)
    else await api.addDomain(input)
    toast(editing.value ? 'Domain updated' : 'Domain added', 'ok')
    editor.value = false
    await reload()
  } catch (e) { toast('Save failed: ' + e, 'err') }
  finally { busy.value = false }
}

async function del(d) {
  const n = countFor(d.id)
  const msg = n > 0
    ? `Delete "${d.name}"? Its ${n} entries will be kept but ungrouped.`
    : `Delete "${d.name}"?`
  if (!confirm(msg)) return
  try { await api.deleteDomain(d.id); toast('Domain deleted', 'ok'); await reload() }
  catch (e) { toast('Delete failed: ' + e, 'err') }
}

async function openUrl(url) {
  try { await api.openUrl(url) }
  catch (e) { toast('Cannot open: ' + e, 'err') }
}

onMounted(reload)
</script>
