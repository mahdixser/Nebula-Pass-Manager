<template>
  <div ref="drift" class="star-drift" aria-hidden="true">
    <canvas ref="cv" class="starfield"></canvas>
    <div v-if="meteorOn" class="star-meteor"></div>
  </div>
</template>

<script setup>
import { onMounted, onBeforeUnmount, ref, computed, watch } from 'vue'
import { prefs } from '../personalize.js'

const cv = ref(null)
const drift = ref(null)
let ctx
let redrawTimer = 0

const meteorOn = computed(() => prefs.stars && prefs.motion === 'full')

function isLight() {
  return document.documentElement.dataset.theme === 'light'
}

function drawStars() {
  const el = cv.value
  if (!el || !ctx) return
  const dpr = Math.min(window.devicePixelRatio || 1, 2)
  const w = window.innerWidth
  const h = window.innerHeight
  el.width = w * dpr
  el.height = h * dpr
  el.style.width = w + 'px'
  el.style.height = h + 'px'
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
  ctx.clearRect(0, 0, w, h)

  const density = Math.min(1, Math.max(0, Number(prefs.starDensity) || 0.5))
  const count = Math.max(24, Math.floor((w * h) / 14000 * (0.4 + density)))
  const light = isLight()

  for (let i = 0; i < count; i++) {
    const x = Math.random() * w
    const y = Math.random() * h
    const z = Math.random() * 0.8 + 0.2
    const r = (Math.random() * 1.1 + 0.35) * z
    const a = 0.18 + Math.random() * 0.55 * z
    ctx.globalAlpha = light ? a * 0.8 : a
    ctx.fillStyle = light
      ? 'rgba(96, 82, 168, 1)'
      : (z > 0.72 ? '#ffffff' : '#c7d2fe')
    ctx.beginPath()
    ctx.arc(x, y, r, 0, Math.PI * 2)
    ctx.fill()
  }
  ctx.globalAlpha = 1
}

function scheduleRedraw() {
  clearTimeout(redrawTimer)
  redrawTimer = setTimeout(drawStars, 120)
}

function onMove(e) {
  if (prefs.motion !== 'full' || !drift.value) return
  const mx = (e.clientX / window.innerWidth - 0.5) * 12
  const my = (e.clientY / window.innerHeight - 0.5) * 12
  drift.value.style.transform = `translate3d(${mx.toFixed(1)}px, ${my.toFixed(1)}px, 0)`
}

function onResize() {
  scheduleRedraw()
}

onMounted(() => {
  ctx = cv.value.getContext('2d')
  drawStars()
  window.addEventListener('resize', onResize)
  window.addEventListener('pointermove', onMove, { passive: true })
})

onBeforeUnmount(() => {
  clearTimeout(redrawTimer)
  window.removeEventListener('resize', onResize)
  window.removeEventListener('pointermove', onMove)
})

watch(() => [prefs.starDensity, prefs.stars, prefs.theme], drawStars)
</script>
