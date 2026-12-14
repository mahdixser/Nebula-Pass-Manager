<template>
  <div class="modal-backdrop" @click.self="$emit('close')">
    <div class="modal glass-strong">
      <div class="modal-head">
        <h3>{{ entry ? 'Edit entry' : 'New entry' }}</h3>
        <button class="btn-icon" @click="$emit('close')">✕</button>
      </div>

      <form @submit.prevent="save">
        <div class="field">
          <label>Title</label>
          <input class="input" v-model="form.title" placeholder="e.g. GitHub, Email, Bank card" />
        </div>

        <div class="row row-wrap" style="gap:12px">
          <div class="field" style="flex:1; min-width:180px">
            <label>Domain</label>
            <select v-model="form.domain_id">
              <option :value="null">— none —</option>
              <option v-for="d in domains" :key="d.id" :value="d.id">{{ d.name }}</option>
            </select>
          </div>
          <div class="field" style="flex:1; min-width:160px">
            <label>Category</label>
            <select v-model="form.category">
              <option value="login">Login</option>
              <option value="2fa">2FA</option>
              <option value="note">Secure note</option>
              <option value="card">Card</option>
              <option value="identity">Identity</option>
            </select>
          </div>
        </div>

        <div class="field">
          <label>Username / email <span class="muted">(optional)</span></label>
          <input class="input" v-model="form.username" placeholder="user@example.com" />
        </div>

        <div class="field">
          <label>Password <span class="muted">(optional — leave empty for user-only / 2FA entries)</span></label>
          <div class="row">
            <input class="input mono" :type="showPw ? 'text' : 'password'" v-model="form.password" />
            <button type="button" class="btn" @click="showPw = !showPw">{{ showPw ? '🙈' : '👁' }}</button>
            <button type="button" class="btn" @click="generate">✨ Generate</button>
          </div>
          <div v-if="form.password" class="meter">
            <span :style="{ width: (strength/4*100)+'%', background: strengthColor }"></span>
          </div>
        </div>

        <div class="field" v-if="form.category === '2fa' || form.totp_secret">
          <label>2FA secret (base32) <span class="muted">— or paste an otpauth:// URI.</span></label>
          <input class="input mono" v-model="totpInput" placeholder="JBSWY3DPEHPK3PXP  or  otpauth://totp/..." @change="onTotpInput" />
          <div v-if="totpPreview" class="row" style="margin-top:8px">
            <span class="totp-code">{{ totpPreview.code }}</span>
            <span class="dim" style="font-size:12px">refreshes in {{ totpPreview.seconds_remaining }}s</span>
            <span class="spacer"></span>
            <button type="button" class="btn btn-ghost" @click="refreshTotp">↻</button>
          </div>
        </div>

        <div class="field">
          <label>Notes</label>
          <textarea v-model="form.notes" placeholder="Recovery codes, security questions, anything…"></textarea>
        </div>

        <div class="field">
          <label>Custom fields</label>
          <div v-for="(cf, i) in form.custom_fields" :key="i" class="row" style="margin-bottom:8px">
            <input class="input" v-model="cf.name" placeholder="name" />
            <input class="input mono" :type="cf.hidden ? 'password' : 'text'" v-model="cf.value" placeholder="value" />
            <button type="button" class="btn-icon" :title="cf.hidden ? 'show' : 'hide'" @click="cf.hidden = !cf.hidden">{{ cf.hidden ? '👁' : '🙈' }}</button>
            <button type="button" class="btn-icon" title="remove" @click="form.custom_fields.splice(i,1)">🗑</button>
          </div>
          <button type="button" class="btn btn-ghost" @click="form.custom_fields.push({ name:'', value:'', hidden:false })">＋ Add field</button>
        </div>

        <label class="check" style="display:flex; align-items:center; gap:8px; margin:14px 0; cursor:pointer">
          <input type="checkbox" v-model="form.favorite" /> Mark as favorite
        </label>

        <div class="row" style="justify-content:flex-end; gap:10px; margin-top:8px">
          <button type="button" class="btn" @click="$emit('close')">Cancel</button>
          <button type="submit" class="btn btn-primary" :disabled="!form.title.trim() || busy">
            {{ busy ? 'Saving…' : (entry ? 'Save changes' : 'Add entry') }}
          </button>
        </div>
      </form>
    </div>
  </div>
</template>

<script setup>
import { ref, reactive, computed, onMounted, onBeforeUnmount } from 'vue'
import { api } from '../api.js'
import { toast } from '../store.js'

const props = defineProps({ entry: Object, domains: Array })
const emit = defineEmits(['close', 'saved'])

const busy = ref(false)
const showPw = ref(false)
const totpInput = ref('')
const totpPreview = ref(null)
let totpTimer = null

const form = reactive({
  domain_id: null,
  title: '',
  category: 'login',
  username: '',
  password: '',
  notes: '',
  totp_secret: '',
  custom_fields: [],
  favorite: false
})

onMounted(async () => {
  if (props.entry) {
    Object.assign(form, {
      domain_id: props.entry.domain_id || null,
      title: props.entry.title || '',
      category: props.entry.category || 'login',
      username: props.entry.username || '',
      password: props.entry.password || '',
      notes: props.entry.notes || '',
      totp_secret: props.entry.totp_secret || '',
      custom_fields: (props.entry.custom_fields || []).map((c) => ({ ...c })),
      favorite: !!props.entry.favorite
    })
    totpInput.value = props.entry.totp_secret || ''
    if (form.totp_secret) await refreshTotp()
  }
  if (form.totp_secret) startTotpTimer()
})

onBeforeUnmount(() => { if (totpTimer) clearInterval(totpTimer) })

const strength = computed(() => form.password ? api.checkPasswordStrength(form.password) : 0)
const strengthColor = computed(() => ['#fb7185','#fb7185','#fbbf24','#34d399','#34d399'][strength.value] || '#7e7aa8')

async function generate() {
  const pw = await api.generatePassword({ length: 20, upper: true, lower: true, digits: true, symbols: true, avoid_ambiguous: true })
  form.password = pw
  showPw.value = true
}

async function onTotpInput() {
  const v = totpInput.value.trim()
  if (!v) { form.totp_secret = ''; totpPreview.value = null; return }
  if (v.startsWith('otpauth://')) {
    try {
      const p = await api.parseOtpauth(v)
      form.totp_secret = p.base32
      toast('Parsed 2FA URI' + (p.issuer ? ' from ' + p.issuer : ''), 'ok')
    } catch (e) {
      toast('Invalid otpauth URI: ' + e, 'err')
      form.totp_secret = ''
    }
  } else {
    form.totp_secret = v.replace(/\s+/g, '').toUpperCase()
  }
  await refreshTotp()
  startTotpTimer()
}

async function refreshTotp() {
  if (!form.totp_secret) { totpPreview.value = null; return }
  try { totpPreview.value = await api.totpPreview(form.totp_secret) }
  catch (e) { totpPreview.value = null; toast('Bad TOTP secret: ' + e, 'err') }
}

function startTotpTimer() {
  if (totpTimer) clearInterval(totpTimer)
  totpTimer = setInterval(() => {
    if (totpPreview.value && totpPreview.value.seconds_remaining <= 1) refreshTotp()
    else if (totpPreview.value) totpPreview.value.seconds_remaining--
  }, 1000)
}

async function save() {
  busy.value = true
  try {
    const input = {
      domain_id: form.domain_id || null,
      title: form.title.trim(),
      category: form.category,
      username: form.username,
      password: form.password,
      notes: form.notes,
      totp_secret: form.totp_secret,
      custom_fields: form.custom_fields.filter((c) => c.name.trim() || c.value),
      favorite: form.favorite
    }
    let saved
    if (props.entry) saved = await api.updateEntry(props.entry.id, input)
    else saved = await api.addEntry(input)
    toast(props.entry ? 'Entry updated' : 'Entry added', 'ok')
    emit('saved', saved)
  } catch (e) {
    toast('Save failed: ' + e, 'err')
  } finally {
    busy.value = false
  }
}
</script>

<style scoped>
.check { display:flex; align-items:center; gap:8px; font-size:13px; color:var(--text-dim) }
</style>
