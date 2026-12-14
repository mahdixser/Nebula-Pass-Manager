import { createApp } from 'vue'
import App from './App.vue'
import './style.css'
import './personalize.js'
import { installRipple } from './personalize.js'

installRipple()
createApp(App).mount('#app')
