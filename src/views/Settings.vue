<template>
  <div>
    <div class="page-header">
      <h2 class="page-title">Settings</h2>
    </div>

    <div class="card setting-card stagger" style="--i:0">
      <div class="card-head">
        <div style="font-weight:700">Personalize</div>
        <span class="muted" style="font-size:12px">Themes, background and effects — saved automatically</span>
      </div>

      <div class="sec-label">Theme</div>
      <div class="theme-grid">
        <button
          v-for="(t, key) in themes"
          :key="key"
          type="button"
          class="theme-swatch"
          :class="{ active: prefs.theme === key && !prefs.accent && !harmonyActive }"
          @click="pickTheme(key)"
        >
          <span class="chip" :style="{ background: t.swatch }"></span>
          <span class="tname">{{ t.name }}</span>
        </button>
      </div>

      <div class="sec-label">Accent color</div>
      <div class="ctrl-row">
        <input type="color" :value="accentPick" @input="onAccentInput" />
        <button class="btn" @click="resetAccent">Use theme accent</button>
        <span class="muted" style="font-size:12px" v-if="harmonyActive">background harmony is overriding the accent</span>
      </div>

      <div class="sec-label">Background</div>
      <div
        class="bg-preview"
        :style="prefs.customBg ? { backgroundImage: 'url(' + prefs.customBg + ')' } : {}"
      >
        <span v-if="!prefs.customBg">No custom background — pick an image below</span>
      </div>
      <div class="ctrl-row">
        <button class="btn btn-primary" @click="$refs.fileEl.click()">🖼 Choose image…</button>
        <button class="btn" v-if="prefs.customBg" @click="clearBg">Remove</button>
        <input ref="fileEl" type="file" accept="image/*" style="display:none" @change="onBgFile" />
      </div>
      <div class="ctrl-row" v-if="prefs.customBg">
        <label>Overlay dim</label>
        <input type="range" min="0" max="75" step="1" v-model.number="dimPct" />
        <span class="val">{{ dimPct }}%</span>
      </div>
      <div class="ctrl-row" v-if="prefs.customBg">
        <label>Background blur</label>
        <input type="range" min="0" max="24" step="1" v-model.number="prefs.bgBlur" />
        <span class="val">{{ prefs.bgBlur }}px</span>
      </div>
      <div class="ctrl-row" v-if="prefs.customBg">
        <label>Fit</label>
        <select style="max-width:180px" v-model="prefs.bgFit">
          <option value="cover">Cover</option>
          <option value="contain">Contain</option>
          <option value="tile">Tile</option>
        </select>
      </div>

      <div class="sec-label">Adaptive harmony</div>
      <div class="ctrl-row">
        <span class="data-toggle" @click="prefs.autoHarmony = !prefs.autoHarmony">
          <span class="switch" :class="{ on: prefs.autoHarmony }"></span>
          Match colors to my background automatically
        </span>
      </div>
      <div class="muted" style="font-size:12px; margin-bottom:4px">
        Analyzes the dominant hue and brightness of your background image and
        derives an accent color that matches it. Your chosen theme still controls
        the background, surfaces and text; only the accent follows the image.
      </div>

      <div class="sec-label">Effects</div>
      <div class="ctrl-row">
        <span class="data-toggle" @click="prefs.stars = !prefs.stars">
          <span class="switch" :class="{ on: prefs.stars }"></span>
          Starfield
        </span>
      </div>
      <div class="ctrl-row">
        <label>Star density</label>
        <input type="range" min="0" max="100" step="5" v-model.number="densityPct" />
        <span class="val">{{ densityPct }}%</span>
      </div>
      <div class="ctrl-row">
        <label>Glass blur</label>
        <input type="range" min="0" max="30" step="1" v-model.number="prefs.glassBlur" />
        <span class="val">{{ prefs.glassBlur }}px</span>
      </div>
      <div class="ctrl-row">
        <label>Corner radius</label>
        <input type="range" min="8" max="24" step="1" v-model.number="prefs.radius" />
        <span class="val">{{ prefs.radius }}px</span>
      </div>
      <div class="ctrl-row">
        <label>Motion</label>
        <select style="max-width:180px" v-model="prefs.motion">
          <option value="full">Full animations</option>
          <option value="reduced">Reduced</option>
          <option value="off">Off</option>
        </select>
      </div>
    </div>

    <div class="card setting-card stagger" style="--i:1">
      <div style="font-weight:700; margin-bottom:4px">Master account</div>
      <div class="dim" style="font-size:13px; margin-bottom:14px">
        Signed in as <b>{{ store.username }}</b>. Changing the password re-encrypts
        every entry with a freshly derived key.
      </div>
      <div class="field">
        <label>New master password</label>
        <input class="input mono" :type="showPw?'text':'password'" v-model="newPw" placeholder="at least 6 characters" />
        <label class="check"><input type="checkbox" v-model="showPw" /> show</label>
        <div v-if="newPw" class="meter">
          <span :style="{ width:(strength/4*100)+'%', background: strengthColor }"></span>
        </div>
      </div>
      <div class="field">
        <label>Confirm</label>
        <input class="input mono" :type="showPw?'text':'password'" v-model="confirmPw" />
      </div>
      <button class="btn btn-primary" :disabled="!newPw || newPw!==confirmPw || busy" @click="changePw">
        {{ busy ? 'Re-encrypting…' : 'Change password' }}
      </button>
      <p class="dim" style="font-size:12px; margin-top:10px">
        Note: this does NOT change the credentials needed to restore existing
        backups — those still require the username + password in effect when the
        backup was created.
      </p>
    </div>

    <div class="card setting-card stagger" style="--i:2">
      <div style="font-weight:700; margin-bottom:14px">Auto-lock</div>
      <div class="row" style="gap:12px">
        <label class="check" style="font-size:14px; color:var(--text)">
          <input type="checkbox" v-model="autolockEnabled" /> Lock vault after
        </label>
        <input class="input" type="number" min="0" style="width:90px" v-model.number="autolockMins" />
        <span class="dim">minutes of inactivity (0 = off)</span>
      </div>
    </div>

    <div class="card setting-card stagger" style="--i:3">
      <div style="font-weight:700; margin-bottom:4px">Automatic backups</div>
      <div class="dim" style="font-size:13px; margin-bottom:14px">
        When enabled, an encrypted backup is written to the backups folder on the
        schedule below. Older backups are pruned automatically.
      </div>
      <div class="row" style="gap:12px; flex-wrap:wrap; margin-bottom:14px">
        <label class="check" style="font-size:14px; color:var(--text)">
          <input type="checkbox" v-model="sched.enabled" /> Enable
        </label>
        <span class="dim">every</span>
        <input class="input" type="number" min="1" style="width:90px" v-model.number="sched.every" />
        <select v-model="sched.unit" style="width:120px">
          <option v-for="u in units" :key="u" :value="u">{{ u }}</option>
        </select>
      </div>
      <div class="field">
        <label>Keep most recent</label>
        <div class="row">
          <input class="input" type="number" min="1" style="width:90px" v-model.number="maxBackups" />
          <span class="dim">backups (older auto-backups are deleted)</span>
        </div>
      </div>
      <div class="dim" style="font-size:12px; margin-bottom:10px" v-if="sched.last_run">
        Last automatic backup: {{ new Date(sched.last_run).toLocaleString() }}
      </div>
      <button class="btn btn-primary" :disabled="saving" @click="save">
        {{ saving ? 'Saving…' : 'Save settings' }}
      </button>
    </div>

    <div class="card stagger" style="--i:4">
      <div style="font-weight:700; margin-bottom:6px">Security notes</div>
      <ul class="dim" style="font-size:13px; line-height:1.7; margin:0; padding-left:18px">
        <li>Master key = Argon2id(password, vault_salt ‖ username) — 256 MiB / 3 iters.</li>
        <li>Field-level AES-256-GCM with per-row AAD binding.</li>
        <li>Backups encrypted with the master key; restoring needs username + password.</li>
        <li>Fully offline — no network, no accounts, no telemetry.</li>
      </ul>
    </div>
  </div>
</template>

<script setup>
import { ref, reactive, computed, onMounted, watch } from 'vue'
import { api } from '../api.js'
import { store, toast } from '../store.js'
import { prefs, THEMES, importImageFile, recomputeHarmony } from '../personalize.js'

const themes = THEMES
const fileEl = ref(null)
const accentPick = ref(prefs.accent || THEMES[prefs.theme].vars['--accent'])

const harmonyActive = computed(() => prefs.autoHarmony && !!prefs.customBg && !prefs.accent)
const dimPct = computed({
  get: () => Math.round((prefs.bgDim || 0) * 100),
  set: (v) => { prefs.bgDim = Math.max(0, Math.min(75, Number(v) || 0)) / 100 }
})
const densityPct = computed({
  get: () => Math.round((prefs.starDensity || 0) * 100),
  set: (v) => { prefs.starDensity = Math.max(0, Math.min(100, Number(v) || 0)) / 100 }
})

watch(() => prefs.theme, (t) => {
  if (!prefs.accent) accentPick.value = THEMES[t].vars['--accent']
})

function pickTheme(key) {
  prefs.theme = key
  prefs.accent = ''
  accentPick.value = THEMES[key].vars['--accent']
}

function onAccentInput(e) {
  accentPick.value = e.target.value
  prefs.accent = e.target.value
}

function resetAccent() {
  prefs.accent = ''
  accentPick.value = THEMES[prefs.theme].vars['--accent']
}

async function onBgFile(e) {
  const f = e.target.files && e.target.files[0]
  if (!f) return
  try {
    await importImageFile(f)
    toast('Background updated' + (prefs.autoHarmony ? ' — colors adapted' : ''), 'ok')
  } catch (err) {
    toast('Could not load image: ' + err, 'err')
  }
  e.target.value = ''
}

async function clearBg() {
  prefs.customBg = ''
  prefs.harmony = null
  await recomputeHarmony()
}

const newPw = ref('')
const confirmPw = ref('')
const showPw = ref(false)
const busy = ref(false)
const saving = ref(false)

const autolockEnabled = ref(false)
const autolockMins = ref(15)
const maxBackups = ref(25)

const units = ['minutes','hours','days','weeks','months']
const sched = reactive({ enabled:false, every:24, unit:'hours', last_run:null })

const strength = computed(() => newPw.value ? api.checkPasswordStrength(newPw.value) : 0)
const strengthColor = computed(() => ['#fb7185','#fb7185','#fbbf24','#34d399','#34d399'][strength.value] || '#7e7aa8')

async function load() {
  try {
    const s = await api.settingsGet()
    sched.enabled = s.schedule.enabled
    sched.every = s.schedule.every
    sched.unit = s.schedule.unit
    sched.last_run = s.schedule.last_run
    maxBackups.value = s.max_backups
    autolockMins.value = s.autolock_secs ? Math.round(s.autolock_secs / 60) : 0
    autolockEnabled.value = autolockMins.value > 0
  } catch (e) { toast('Settings load failed: ' + e, 'err') }
}

async function save() {
  saving.value = true
  try {
    const s = {
      schema_version: 1,
      schedule: {
        enabled: sched.enabled,
        every: Math.max(1, Number(sched.every) || 1),
        unit: sched.unit,
        last_run: sched.last_run
      },
      autolock_secs: autolockEnabled.value ? Math.max(1, Number(autolockMins) || 1) * 60 : 0,
      max_backups: Math.max(1, Number(maxBackups) || 1)
    }
    await api.settingsSave(s)
    toast('Settings saved', 'ok')
  } catch (e) { toast('Save failed: ' + e, 'err') }
  finally { saving.value = false }
}

async function changePw() {
  if (newPw.value.length < 6) { toast('Password too short', 'err'); return }
  if (newPw.value !== confirmPw.value) { toast('Passwords do not match', 'err'); return }
  busy.value = true
  try {
    await api.changePassword(newPw.value)
    toast('Master password changed — all entries re-encrypted.', 'ok')
    newPw.value = ''; confirmPw.value = ''
  } catch (e) { toast('Change failed: ' + e, 'err') }
  finally { busy.value = false }
}

onMounted(load)
</script>

<style scoped>
.card-head { display:flex; align-items:baseline; justify-content:space-between; gap:10px; margin-bottom:14px; flex-wrap:wrap }
.sec-label { font-size:12px; font-weight:800; text-transform:uppercase; letter-spacing:0.08em; color:var(--text-faint); margin:18px 0 10px }
.check { font-size:13px; color:var(--text-dim); display:flex; align-items:center; gap:8px; cursor:pointer }
</style>
