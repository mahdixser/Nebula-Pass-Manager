import { reactive, watch } from 'vue'

const KEY = 'nebula.prefs.v1'

export const THEMES = {
  nebula: {
    name: 'Nebula',
    mode: 'dark',
    swatch: 'linear-gradient(135deg,#7c3aed,#38bdf8 55%,#f472b6)',
    vars: {
      '--bg-0': '#05030f',
      '--bg-1': '#0a0820',
      '--bg-2': '#120a35',
      '--nebula-1': 'rgba(124, 58, 237, 0.32)',
      '--nebula-2': 'rgba(56, 189, 248, 0.24)',
      '--nebula-3': 'rgba(236, 72, 153, 0.22)',
      '--glass-bg': 'rgba(167, 139, 250, 0.055)',
      '--glass-bg-strong': 'rgba(24, 20, 52, 0.86)',
      '--glass-border': 'rgba(255, 255, 255, 0.09)',
      '--text': '#eceaf6',
      '--text-dim': '#b7b3d4',
      '--text-faint': '#8480a6',
      '--accent': '#a78bfa',
      '--accent-rgb': '167,139,250',
      '--accent-2': '#38bdf8',
      '--accent-3': '#f472b6',
      '--on-accent': '#0a0820',
      '--input-bg': 'rgba(167, 139, 250, 0.07)',
      '--sidebar-bg': 'rgba(167, 139, 250, 0.04)',
      '--arrow': "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 12 12'%3E%3Cpath fill='%23b7b3d4' d='M2 4l4 4 4-4'/%3E%3C/svg%3E\")"
    }
  },
  aurora: {
    name: 'Aurora',
    mode: 'dark',
    swatch: 'linear-gradient(135deg,#10b981,#2dd4bf 55%,#3b82f6)',
    vars: {
      '--bg-0': '#03110d',
      '--bg-1': '#05201a',
      '--bg-2': '#0a2d24',
      '--nebula-1': 'rgba(16, 185, 129, 0.28)',
      '--nebula-2': 'rgba(45, 212, 191, 0.22)',
      '--nebula-3': 'rgba(59, 130, 246, 0.20)',
      '--glass-bg': 'rgba(52, 211, 153, 0.055)',
      '--glass-bg-strong': 'rgba(14, 46, 38, 0.86)',
      '--glass-border': 'rgba(190, 255, 230, 0.10)',
      '--text': '#e6fff4',
      '--text-dim': '#b4e6d2',
      '--text-faint': '#7bb1a0',
      '--accent': '#34d399',
      '--accent-rgb': '52,211,153',
      '--accent-2': '#2dd4bf',
      '--accent-3': '#a3e635',
      '--on-accent': '#032017',
      '--input-bg': 'rgba(52, 211, 153, 0.07)',
      '--sidebar-bg': 'rgba(52, 211, 153, 0.04)',
      '--arrow': "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 12 12'%3E%3Cpath fill='%23b4e6d2' d='M2 4l4 4 4-4'/%3E%3C/svg%3E\")"
    }
  },
  ocean: {
    name: 'Ocean',
    mode: 'dark',
    swatch: 'linear-gradient(135deg,#0369a1,#0ea5e9 55%,#6366f1)',
    vars: {
      '--bg-0': '#020617',
      '--bg-1': '#041e33',
      '--bg-2': '#062a4a',
      '--nebula-1': 'rgba(2, 132, 199, 0.30)',
      '--nebula-2': 'rgba(14, 165, 233, 0.22)',
      '--nebula-3': 'rgba(99, 102, 241, 0.20)',
      '--glass-bg': 'rgba(56, 189, 248, 0.055)',
      '--glass-bg-strong': 'rgba(10, 36, 62, 0.86)',
      '--glass-border': 'rgba(190, 230, 255, 0.10)',
      '--text': '#e4f2ff',
      '--text-dim': '#b0d2ec',
      '--text-faint': '#7ba3c2',
      '--accent': '#38bdf8',
      '--accent-rgb': '56,189,248',
      '--accent-2': '#818cf8',
      '--accent-3': '#22d3ee',
      '--on-accent': '#04121f',
      '--input-bg': 'rgba(56, 189, 248, 0.07)',
      '--sidebar-bg': 'rgba(56, 189, 248, 0.04)',
      '--arrow': "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 12 12'%3E%3Cpath fill='%23b0d2ec' d='M2 4l4 4 4-4'/%3E%3C/svg%3E\")"
    }
  },
  ember: {
    name: 'Ember',
    mode: 'dark',
    swatch: 'linear-gradient(135deg,#f97316,#fbbf24 55%,#ef4444)',
    vars: {
      '--bg-0': '#0f0502',
      '--bg-1': '#1a0a04',
      '--bg-2': '#2a0f08',
      '--nebula-1': 'rgba(249, 115, 22, 0.28)',
      '--nebula-2': 'rgba(251, 191, 36, 0.20)',
      '--nebula-3': 'rgba(239, 68, 68, 0.20)',
      '--glass-bg': 'rgba(251, 146, 60, 0.055)',
      '--glass-bg-strong': 'rgba(50, 24, 12, 0.86)',
      '--glass-border': 'rgba(255, 220, 190, 0.10)',
      '--text': '#fff1e4',
      '--text-dim': '#eccbb2',
      '--text-faint': '#b2917c',
      '--accent': '#fb923c',
      '--accent-rgb': '251,146,60',
      '--accent-2': '#fbbf24',
      '--accent-3': '#f87171',
      '--on-accent': '#1c0a02',
      '--input-bg': 'rgba(251, 146, 60, 0.07)',
      '--sidebar-bg': 'rgba(251, 146, 60, 0.04)',
      '--arrow': "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 12 12'%3E%3Cpath fill='%23eccbb2' d='M2 4l4 4 4-4'/%3E%3C/svg%3E\")"
    }
  },
  rose: {
    name: 'Rose',
    mode: 'dark',
    swatch: 'linear-gradient(135deg,#ec4899,#f472b6 55%,#a855f7)',
    vars: {
      '--bg-0': '#0d0209',
      '--bg-1': '#1d0512',
      '--bg-2': '#2a0a1c',
      '--nebula-1': 'rgba(236, 72, 153, 0.28)',
      '--nebula-2': 'rgba(244, 114, 182, 0.20)',
      '--nebula-3': 'rgba(168, 85, 247, 0.20)',
      '--glass-bg': 'rgba(244, 114, 182, 0.055)',
      '--glass-bg-strong': 'rgba(50, 14, 32, 0.86)',
      '--glass-border': 'rgba(255, 210, 235, 0.10)',
      '--text': '#ffeaf5',
      '--text-dim': '#eebed6',
      '--text-faint': '#bd8ba6',
      '--accent': '#f472b6',
      '--accent-rgb': '244,114,182',
      '--accent-2': '#c084fc',
      '--accent-3': '#fb7185',
      '--on-accent': '#220615',
      '--input-bg': 'rgba(244, 114, 182, 0.07)',
      '--sidebar-bg': 'rgba(244, 114, 182, 0.04)',
      '--arrow': "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 12 12'%3E%3Cpath fill='%23eebed6' d='M2 4l4 4 4-4'/%3E%3C/svg%3E\")"
    }
  },
  graphite: {
    name: 'Graphite',
    mode: 'dark',
    swatch: 'linear-gradient(135deg,#475569,#94a3b8 55%,#e2e8f0)',
    vars: {
      '--bg-0': '#06070a',
      '--bg-1': '#0c0e13',
      '--bg-2': '#13161d',
      '--nebula-1': 'rgba(148, 163, 184, 0.16)',
      '--nebula-2': 'rgba(203, 213, 225, 0.10)',
      '--nebula-3': 'rgba(100, 116, 139, 0.16)',
      '--glass-bg': 'rgba(148, 163, 184, 0.05)',
      '--glass-bg-strong': 'rgba(24, 27, 35, 0.88)',
      '--glass-border': 'rgba(226, 232, 240, 0.10)',
      '--text': '#eef1f6',
      '--text-dim': '#b9c1cf',
      '--text-faint': '#818ba0',
      '--accent': '#cbd5e1',
      '--accent-rgb': '203,213,225',
      '--accent-2': '#94a3b8',
      '--accent-3': '#e2e8f0',
      '--on-accent': '#0b0d12',
      '--input-bg': 'rgba(148, 163, 184, 0.06)',
      '--sidebar-bg': 'rgba(148, 163, 184, 0.035)',
      '--arrow': "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 12 12'%3E%3Cpath fill='%23b9c1cf' d='M2 4l4 4 4-4'/%3E%3C/svg%3E\")"
    }
  },
  pearl: {
    name: 'Pearl',
    mode: 'light',
    swatch: 'linear-gradient(135deg,#e9d5ff,#bae6fd 55%,#fbcfe8)',
    vars: {
      '--bg-0': '#eef0fb',
      '--bg-1': '#f4efff',
      '--bg-2': '#fdf7f2',
      '--nebula-1': 'rgba(124, 58, 237, 0.14)',
      '--nebula-2': 'rgba(56, 189, 248, 0.12)',
      '--nebula-3': 'rgba(236, 72, 153, 0.10)',
      '--glass-bg': 'rgba(255, 255, 255, 0.55)',
      '--glass-bg-strong': 'rgba(255, 255, 255, 0.92)',
      '--glass-border': 'rgba(30, 25, 70, 0.10)',
      '--text': '#221c46',
      '--text-dim': '#4c4677',
      '--text-faint': '#8b86ad',
      '--accent': '#7c3aed',
      '--accent-rgb': '124,58,237',
      '--accent-2': '#0284c7',
      '--accent-3': '#db2777',
      '--on-accent': '#ffffff',
      '--input-bg': 'rgba(255, 255, 255, 0.72)',
      '--sidebar-bg': 'rgba(255, 255, 255, 0.42)',
      '--arrow': "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 12 12'%3E%3Cpath fill='%234c4677' d='M2 4l4 4 4-4'/%3E%3C/svg%3E\")"
    }
  }
}

function loadPrefs() {
  try { return JSON.parse(localStorage.getItem(KEY)) || {} } catch { return {} }
}

export const prefs = reactive({
  theme: 'nebula',
  accent: '',
  customBg: '',
  bgDim: 0.28,
  bgBlur: 0,
  bgFit: 'contain',
  autoHarmony: true,
  harmony: null,
  stars: true,
  starDensity: 0.5,
  glassBlur: 10,
  radius: 14,
  motion: 'full',
  ...loadPrefs()
})

function clamp(v, a, b) { return Math.min(b, Math.max(a, v)) }

function hexToRgb(hex) {
  const m = hex.replace('#', '')
  const v = m.length === 3 ? m.split('').map((c) => c + c).join('') : m
  const n = parseInt(v, 16)
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255]
}

function rgbToHsl(r, g, b) {
  r /= 255; g /= 255; b /= 255
  const max = Math.max(r, g, b), min = Math.min(r, g, b)
  let h = 0
  const l = (max + min) / 2
  const d = max - min
  const s = d === 0 ? 0 : d / (1 - Math.abs(2 * l - 1))
  if (d !== 0) {
    if (max === r) h = ((g - b) / d) % 6
    else if (max === g) h = (b - r) / d + 2
    else h = (r - g) / d + 4
    h *= 60
    if (h < 0) h += 360
  }
  return { h, s, l }
}

function hslToHex(h, s, l) {
  h = ((h % 360) + 360) % 360
  const c = (1 - Math.abs(2 * l - 1)) * s
  const x = c * (1 - Math.abs(((h / 60) % 2) - 1))
  const m = l - c / 2
  let [r, g, b] = [0, 0, 0]
  if (h < 60) [r, g, b] = [c, x, 0]
  else if (h < 120) [r, g, b] = [x, c, 0]
  else if (h < 180) [r, g, b] = [0, c, x]
  else if (h < 240) [r, g, b] = [0, x, c]
  else if (h < 300) [r, g, b] = [x, 0, c]
  else [r, g, b] = [c, 0, x]
  const to = (v) => Math.round((v + m) * 255).toString(16).padStart(2, '0')
  return '#' + to(r) + to(g) + to(b)
}

function relLum(r, g, b) { return (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255 }

export function accentVars(hex) {
  const [r, g, b] = hexToRgb(hex)
  const { h } = rgbToHsl(r, g, b)
  const light = relLum(r, g, b) > 0.55
  return {
    '--accent': hex,
    '--accent-rgb': `${r},${g},${b}`,
    '--accent-2': hslToHex(h + 42, 0.72, light ? 0.42 : 0.62),
    '--accent-3': hslToHex(h - 60, 0.72, light ? 0.45 : 0.60),
    '--on-accent': light ? '#0b0d12' : '#ffffff'
  }
}

export function harmonyVars(a) {
  const light = a.lum > 0.5
  const sat = clamp(a.sat * 1.5, 0.4, 0.78)
  const acc = hslToHex(a.hue, sat, light ? 0.44 : 0.62)
  const [ar, ag, ab] = hexToRgb(acc)
  return {
    '--accent': acc,
    '--accent-rgb': `${ar},${ag},${ab}`,
    '--accent-2': hslToHex(a.hue + 45, sat, light ? 0.42 : 0.58),
    '--accent-3': hslToHex(a.hue - 60, sat, light ? 0.46 : 0.58),
    '--on-accent': light ? '#ffffff' : '#0d0a1e'
  }
}

export function analyzeImage(dataUrl) {
  return new Promise((resolve, reject) => {
    const img = new Image()
    img.onload = () => {
      const S = 48
      const c = document.createElement('canvas')
      c.width = S; c.height = S
      const ctx = c.getContext('2d')
      ctx.drawImage(img, 0, 0, S, S)
      const d = ctx.getImageData(0, 0, S, S).data
      let sr = 0, sg = 0, sb = 0, sl = 0, n = 0
      const bins = new Array(12).fill(0)
      const binHues = new Array(12).fill(0)
      let satSum = 0, satN = 0
      for (let i = 0; i < d.length; i += 4) {
        const [r, g, b] = [d[i], d[i + 1], d[i + 2]]
        sr += r; sg += g; sb += b
        const { h, s, l } = rgbToHsl(r, g, b)
        sl += l
        if (s > 0.14) {
          const bin = Math.floor((h / 360) * 12) % 12
          const w = s * (1 - Math.abs(l - 0.5))
          bins[bin] += w
          binHues[bin] += h * w
          satSum += s
          satN++
        }
        n++
      }
      const avg = [Math.round(sr / n), Math.round(sg / n), Math.round(sb / n)]
      const lum = relLum(avg[0], avg[1], avg[2])
      let best = 0
      for (let i = 1; i < 12; i++) if (bins[i] > bins[best]) best = i
      const hue = bins[best] > 0 ? binHues[best] / bins[best] : 262
      resolve({ lum, hue, sat: satN ? satSum / satN : 0, avg })
    }
    img.onerror = reject
    img.src = dataUrl
  })
}

export async function recomputeHarmony() {
  if (!prefs.customBg) { prefs.harmony = null; return }
  try {
    prefs.harmony = await analyzeImage(prefs.customBg)
  } catch { prefs.harmony = null }
}

export function applyPrefs() {
  const root = document.documentElement
  const theme = THEMES[prefs.theme] || THEMES.nebula
  const vars = { ...theme.vars }
  if (prefs.autoHarmony && prefs.customBg && prefs.harmony) Object.assign(vars, harmonyVars(prefs.harmony))
  if (prefs.accent && /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.test(prefs.accent)) Object.assign(vars, accentVars(prefs.accent))
  for (const [k, v] of Object.entries(vars)) root.style.setProperty(k, v)
  root.style.setProperty('--radius', clamp(Number(prefs.radius) || 14, 8, 24) + 'px')
  root.style.setProperty('--radius-sm', Math.round(clamp(Number(prefs.radius) || 14, 8, 24) * 0.62) + 'px')
  root.style.setProperty('--glass-blur', clamp(Number(prefs.glassBlur), 0, 30) + 'px')
  root.style.setProperty('--bg-dim', clamp(Number(prefs.bgDim) || 0, 0, 0.75))
  root.style.setProperty('--bg-blur', clamp(Number(prefs.bgBlur) || 0, 0, 24) + 'px')
  root.style.setProperty('--bg-repeat', prefs.bgFit === 'tile' ? 'repeat' : 'no-repeat')
  root.style.setProperty('--star-opacity', prefs.stars ? clamp(Number(prefs.starDensity) || 0, 0, 1) : 0)
  const fit = prefs.bgFit === 'contain' ? 'contain' : prefs.bgFit === 'tile' ? 'auto 28%' : 'cover'
  root.style.setProperty('--bg-fit', fit)
  root.dataset.theme = theme.mode
  root.dataset.motion = ['full', 'reduced', 'off'].includes(prefs.motion) ? prefs.motion : 'full'
}

export async function importImageFile(file) {
  const dataUrl = await new Promise((resolve, reject) => {
    const fr = new FileReader()
    fr.onload = () => resolve(fr.result)
    fr.onerror = reject
    fr.readAsDataURL(file)
  })
  const small = await downscale(dataUrl, 1920, 0.85)
  prefs.customBg = small
  await recomputeHarmony()
  return small
}

function downscale(dataUrl, maxSide, quality) {
  return new Promise((resolve, reject) => {
    const img = new Image()
    img.onload = () => {
      const scale = Math.min(1, maxSide / Math.max(img.width, img.height))
      if (scale >= 1 && dataUrl.length < 900000) { resolve(dataUrl); return }
      const c = document.createElement('canvas')
      c.width = Math.max(1, Math.round(img.width * scale))
      c.height = Math.max(1, Math.round(img.height * scale))
      const ctx = c.getContext('2d')
      ctx.drawImage(img, 0, 0, c.width, c.height)
      resolve(c.toDataURL('image/jpeg', quality))
    }
    img.onerror = reject
    img.src = dataUrl
  })
}

watch(
  prefs,
  () => {
    try { localStorage.setItem(KEY, JSON.stringify({ ...prefs })) } catch {}
    applyPrefs()
  },
  { deep: true }
)

applyPrefs()

if (prefs.customBg && !prefs.harmony) recomputeHarmony()

export function installRipple() {
  document.addEventListener(
    'pointerdown',
    (e) => {
      if (prefs.motion === 'off') return
      const el = e.target.closest('.btn, .btn-icon, .nav-item, .entry-row, .theme-swatch, .color-swatch')
      if (!el) return
      const r = el.getBoundingClientRect()
      if (!r.width) return
      const d = Math.max(r.width, r.height) * 2.1
      const s = document.createElement('span')
      s.className = 'ripple'
      s.style.width = s.style.height = d + 'px'
      s.style.left = e.clientX - r.left - d / 2 + 'px'
      s.style.top = e.clientY - r.top - d / 2 + 'px'
      el.appendChild(s)
      setTimeout(() => s.remove(), 520)
    },
    true
  )
}

export function tween(refObj, to, ms = 700) {
  const from = Number(refObj.value) || 0
  const t0 = performance.now()
  function step(t) {
    const p = Math.min(1, (t - t0) / ms)
    const eased = 1 - Math.pow(1 - p, 3)
    refObj.value = Math.round(from + (to - from) * eased)
    if (p < 1) requestAnimationFrame(step)
  }
  requestAnimationFrame(step)
}
