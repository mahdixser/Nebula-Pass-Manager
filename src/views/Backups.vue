<template>
  <div>
    <div class="page-header">
      <div>
        <h2 class="page-title">Backups</h2>
        <div class="page-sub">Encrypted local backups — portable across your devices</div>
      </div>
      <div class="row">
        <button class="btn" @click="openFolder">📂 Open folder</button>
        <button class="btn" @click="exportTo">⭳ Export to file…</button>
        <button class="btn btn-primary" @click="backupNow">⤓ Backup now</button>
      </div>
    </div>

    <div class="card stagger" style="--i:0; margin-bottom:20px">
      <div style="font-weight:700; margin-bottom:6px">How backups work</div>
      <div class="dim" style="font-size:13px; line-height:1.6">
        Every backup is encrypted with a key derived from your <b>username + master
        password</b> (Argon2id + AES-256-GCM). To restore on another device you must
        enter the <b>same username and password</b> used when the backup was created.
        Automatic backups live in <span class="mono">~/.nebulapass/backups/</span>
        (or <span class="mono">%APPDATA%\.nebulapass\backups</span> on Windows) —
        configure the schedule in <b>Settings</b>.
      </div>
    </div>

    <div class="page-header">
      <h3 style="margin:0">Existing backups</h3>
      <button class="btn btn-ghost" @click="reload">↻ Refresh</button>
    </div>

    <div v-if="loading">
      <div class="skeleton" v-for="i in 3" :key="'sk' + i"></div>
    </div>

    <div v-else-if="backups.length === 0" class="empty-state glass">
      <div class="big">⇅</div>
      No backups yet. Click <b>Backup now</b> to create the first one.
    </div>

    <TransitionGroup v-else tag="div" name="list" style="margin-top:10px">
      <div v-for="(b, i) in backups" :key="b.path" class="entry-row clickless"
        :style="{ '--i': i > 11 ? 11 : i, gridTemplateColumns: '1fr auto auto auto' }">
        <div>
          <div class="entry-title mono" style="font-size:13px">{{ b.filename }}</div>
          <div class="entry-sub">{{ fmtDate(b.created_at) }} · {{ fmtSize(b.size_bytes) }}</div>
        </div>
        <button class="btn-icon" title="import this backup" @click="startImport(b.path)">⤴</button>
        <button class="btn-icon" title="show in folder" @click="openFolder">📂</button>
        <button class="btn-icon" title="delete" @click="del(b)">🗑</button>
      </div>
    </TransitionGroup>

    <hr class="sep" />

    <div class="page-header">
      <h3 style="margin:0">Load a backup</h3>
      <button class="btn" @click="pickImport">＋ Choose .nbkp file…</button>
    </div>
    <div class="dim" style="font-size:13px; margin-bottom:10px">
      Importing a backup <b>wipes the current vault</b> and replaces it with the
      backup's contents. You will be asked for the <b>source</b> system's username
      and password.
    </div>

    <Transition name="backdrop">
      <div v-if="importing" class="modal-backdrop" @click.self="cancelImport">
        <div class="modal glass-strong">
          <div class="modal-head">
            <h3>⚠ Load backup</h3>
            <button class="btn-icon" @click="cancelImport">✕</button>
          </div>

          <div v-if="importPeek" class="peek">
            <div>File: <b class="mono">{{ importingFilename }}</b></div>
            <div>Exported: {{ fmtDate(importPeek.exported_at) }}</div>
            <div>Entries in backup: <b>{{ importPeek.entry_count }}</b></div>
          </div>

          <div class="warn-box">
            This will <b>permanently delete</b> all current entries and domains and
            load the backup in their place. This cannot be undone.
          </div>

          <div class="field">
            <label>Source username <span class="muted">(of the system that made this backup)</span></label>
            <input class="input" v-model="srcUser" autocomplete="off" />
          </div>
          <div class="field">
            <label>Source password</label>
            <input class="input mono" :type="showSrc ? 'text':'password'" v-model="srcPass" autocomplete="off" />
            <label class="check"><input type="checkbox" v-model="showSrc" /> show</label>
          </div>

          <p v-if="importError" class="err">{{ importError }}</p>

          <div class="row" style="justify-content:flex-end; gap:10px">
            <button class="btn" @click="cancelImport">Cancel</button>
            <button class="btn btn-danger" :disabled="!srcUser || !srcPass || busy" @click="doImport">
              {{ busy ? 'Loading…' : 'Wipe & load backup' }}
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </div>
</template>

<script setup>
import { ref } from 'vue'
import { open, save } from '@tauri-apps/plugin-dialog'
import { api } from '../api.js'
import { toast } from '../store.js'

const backups = ref([])
const loading = ref(true)
const importing = ref(false)
const importPath = ref('')
const importingFilename = ref('')
const importPeek = ref(null)
const srcUser = ref('')
const srcPass = ref('')
const showSrc = ref(false)
const importError = ref('')
const busy = ref(false)

function fmtDate(iso) { return new Date(iso).toLocaleString() }
function fmtSize(n) { if (n < 1024) return n + ' B'; if (n < 1048576) return (n/1024).toFixed(1)+' KB'; return (n/1048576).toFixed(1)+' MB' }

async function reload() {
  loading.value = true
  try { backups.value = await api.backupList() }
  catch (e) { toast('Load failed: ' + e, 'err') }
  finally { loading.value = false }
}

async function backupNow() {
  try {
    const m = await api.backupNow()
    toast(`Backup created: ${m.filename}`, 'ok')
    await reload()
  } catch (e) { toast('Backup failed: ' + e, 'err') }
}

async function exportTo() {
  try {
    const path = await save({
      title: 'Export encrypted backup',
      defaultPath: `nebula-pass-${new Date().toISOString().slice(0,10)}.nbkp`,
      filters: [{ name: 'Nebula backup', extensions: ['nbkp'] }]
    })
    if (!path) return
    const m = await api.backupExportTo(path)
    toast(`Exported to ${m.filename}`, 'ok')
  } catch (e) { toast('Export failed: ' + e, 'err') }
}

async function openFolder() {
  try { await api.openBackupsFolder() }
  catch (e) { toast('Cannot open folder: ' + e, 'err') }
}

async function del(b) {
  if (!confirm(`Delete backup ${b.filename}?`)) return
  try { await api.backupDelete(b.path); toast('Deleted', 'ok'); await reload() }
  catch (e) { toast('Delete failed: ' + e, 'err') }
}

async function pickImport() {
  try {
    const path = await open({
      title: 'Choose a Nebula backup',
      multiple: false,
      filters: [{ name: 'Nebula backup', extensions: ['nbkp'] }]
    })
    if (!path) return
    await startImport(path)
  } catch (e) { toast('Pick failed: ' + e, 'err') }
}

async function startImport(path) {
  importPath.value = path
  importingFilename.value = path.split(/[\\/]/).pop()
  srcUser.value = ''; srcPass.value = ''; importError.value = ''; importPeek.value = null
  importing.value = true
  try { importPeek.value = await api.backupPeek(path) }
  catch (e) { importError.value = 'Could not read backup header: ' + e }
}

function cancelImport() {
  importing.value = false
  importPath.value = ''
  importPeek.value = null
  importError.value = ''
}

async function doImport() {
  importError.value = ''
  busy.value = true
  try {
    const n = await api.backupImport(importPath.value, srcUser.value.trim(), srcPass.value)
    toast(`Loaded ${n} entries. Previous data was wiped.`, 'ok')
    importing.value = false
    await reload()
  } catch (e) {
    const msg = String(e)
    if (/decrypt|credential|invalid/i.test(msg)) {
      importError.value = 'Wrong username or password, or the file is not a Nebula backup.'
    } else {
      importError.value = msg
    }
  } finally { busy.value = false }
}

reload()
</script>

<style scoped>
.peek {
  background: rgba(56,189,248,0.08); border:1px solid rgba(56,189,248,0.25);
  border-radius:10px; padding:12px 14px; font-size:13px; line-height:1.7; margin-bottom:14px;
}
.warn-box {
  background: rgba(251,113,133,0.12); border:1px solid rgba(251,113,133,0.4);
  border-radius:10px; padding:12px 14px; font-size:13px; color:#ffd7de; margin-bottom:16px; line-height:1.5;
}
.err { color: var(--bad); font-size:13px; margin: 4px 0 0; }
.check { font-size:12px; color:var(--text-dim); display:flex; align-items:center; gap:6px; cursor:pointer; margin-top:6px }
</style>
