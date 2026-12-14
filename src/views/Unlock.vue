<template>
  <div class="unlock-wrap">
    <div class="unlock-aurora a"></div>
    <div class="unlock-aurora b"></div>
    <div class="glass-strong unlock-card">
      <div class="brand-row">
        <div class="brand-logo big"></div>
        <div>
          <h1 class="title">Nebula Pass Manager</h1>
          <p class="sub">{{ mode === 'register' ? 'Create your vault' : 'Unlock your vault' }}</p>
        </div>
      </div>

      <div v-if="mode === 'register'" class="notice stagger" style="--i:1">
        This is your first launch. Pick a <b>username</b> and a strong <b>master
        password</b> — they encrypt everything on this device and are required
        to unlock and to restore backups. They are never sent anywhere (this
        app is fully offline).
      </div>

      <form @submit.prevent="submit">
        <div class="field stagger" style="--i:2">
          <label>Username</label>
          <input class="input" v-model="username" autocomplete="username" :placeholder="'at least 3 characters'" :disabled="busy" />
        </div>
        <div class="field stagger" style="--i:3">
          <label>Master password</label>
          <input class="input mono" :type="showPw ? 'text' : 'password'" v-model="password" autocomplete="current-password" :placeholder="'at least 6 characters'" :disabled="busy" />
          <div class="row" style="margin-top:4px">
            <label class="check"><input type="checkbox" v-model="showPw" /> show</label>
            <span class="spacer"></span>
            <span v-if="mode === 'register' && password" class="dim" style="font-size:12px">
              strength: <b :style="{color: strengthColor}">{{ strengthLabel }}</b>
            </span>
          </div>
          <div v-if="mode === 'register' && password" class="meter">
            <span :style="{ width: (strengthPct) + '%', background: strengthColor }"></span>
          </div>
        </div>
        <div v-if="mode === 'register'" class="field stagger" style="--i:4">
          <label>Confirm password</label>
          <input class="input mono" :type="showPw ? 'text' : 'password'" v-model="confirm" autocomplete="new-password" :disabled="busy" />
        </div>

        <Transition name="fade">
          <p v-if="error" class="err">{{ error }}</p>
        </Transition>

        <button class="btn btn-primary" style="width:100%; justify-content:center; margin-top:8px" :disabled="busy">
          {{ busy ? 'Working…' : (mode === 'register' ? 'Create vault' : 'Unlock') }}
        </button>
      </form>

      <p class="hint stagger" style="--i:5" v-if="mode === 'unlock'">
        Wrong device? Backups are encrypted with the original username + password.
      </p>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { api } from '../api.js'
import { toast } from '../store.js'

const emit = defineEmits(['unlocked'])

const mode = ref('unlock')
const username = ref('')
const password = ref('')
const confirm = ref('')
const showPw = ref(false)
const busy = ref(false)
const error = ref('')

const strength = computed(() => password.value ? api.checkPasswordStrength(password.value) : 0)
const strengthPct = computed(() => (strength.value / 4) * 100)
const strengthLabel = computed(() => ['Very weak', 'Weak', 'Fair', 'Strong', 'Excellent'][strength.value] || '—')
const strengthColor = computed(() => ['#fb7185', '#fb7185', '#fbbf24', '#34d399', '#34d399'][strength.value] || '#7e7aa8')

onMounted(async () => {
  const exists = await api.vaultExists()
  mode.value = exists ? 'unlock' : 'register'
})

async function submit() {
  error.value = ''
  if (username.value.trim().length < 3) { error.value = 'Username must be at least 3 characters.'; return }
  if (password.value.length < 6) { error.value = 'Password must be at least 6 characters.'; return }
  if (mode.value === 'register' && password.value !== confirm.value) {
    error.value = 'Passwords do not match.'; return
  }
  busy.value = true
  try {
    if (mode.value === 'register') {
      await api.register(username.value.trim(), password.value)
      toast('Vault created. Welcome to Nebula Pass.', 'ok')
    } else {
      await api.unlock(username.value.trim(), password.value)
      toast('Vault unlocked.', 'ok')
    }
    emit('unlocked')
  } catch (e) {
    error.value = String(e).replace(/^Error: /, '') || 'Failed.'
  } finally {
    busy.value = false
  }
}
</script>

<style scoped>
.brand-row { display: flex; align-items: center; gap: 16px; margin-bottom: 22px; }
.brand-logo.big { width: 56px; height: 56px; border-radius: 16px; }
.title { margin: 0; font-size: 22px; font-weight: 800; letter-spacing: -0.01em; }
.sub { margin: 4px 0 0; color: var(--text-faint); font-size: 13px; }
.notice {
  font-size: 12.5px; line-height: 1.6; color: var(--text-dim);
  background: rgba(56, 189, 248, 0.08);
  border: 1px solid rgba(56, 189, 248, 0.25);
  border-radius: 10px; padding: 12px 14px; margin-bottom: 18px;
}
.err { color: var(--bad); font-size: 13px; margin: 6px 0 0; }
.hint { color: var(--text-faint); font-size: 11.5px; margin-top: 14px; text-align: center; }
.check { font-size: 12px; color: var(--text-dim); display: flex; align-items: center; gap: 6px; cursor: pointer; }
</style>
