import './assets/main.css'

import { createApp } from 'vue'
import { createPinia } from 'pinia'

import App from './App.vue'
import router from './router'
import { loginLocation, safeRedirect } from './router/guard'
import { setUnauthorizedHandler } from './lib/api'
import { initTheme } from './lib/theme'
import { useAuthStore } from './stores/auth'

initTheme()

const app = createApp(App)
const pinia = createPinia()

app.use(pinia)
app.use(router)

// Máy chủ báo chưa xác thực giữa chừng: xóa phiên và đưa về màn đăng nhập.
setUnauthorizedHandler(() => {
  useAuthStore(pinia).clear()
  const current = router.currentRoute.value
  if (current.name === 'login') return
  const back = safeRedirect(current.fullPath)
  void router.replace(back ? loginLocation(back) : { name: 'login' })
})

app.mount('#app')
