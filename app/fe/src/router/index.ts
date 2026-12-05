import { createRouter, createWebHistory } from 'vue-router'
import HomeView from '../views/HomeView.vue'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    { path: '/', name: 'home', component: HomeView },
    {
      path: '/spike/auth',
      name: 'auth-spike',
      component: () => import('../views/AuthSpikeView.vue'),
    },
    {
      path: '/spike/echo',
      name: 'echo-spike',
      component: () => import('../views/EchoSpikeView.vue'),
    },
    {
      path: '/spike/echo-private',
      name: 'echo-private-spike',
      component: () => import('../views/PrivateEchoSpikeView.vue'),
    },
  ],
})

export default router
