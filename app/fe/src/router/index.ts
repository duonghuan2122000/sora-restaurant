import { createRouter, createWebHistory } from 'vue-router'
import HomeView from '../views/HomeView.vue'
import { adminRoutes } from './admin'
import { authRoutes } from './auth'
import { branchRoutes } from './branch'
import { installAuthGuard } from './guard'
import { customerRoutes } from './customer'
import { kdsRoutes } from './kds'

export const routes = [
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
  ...authRoutes,
  ...branchRoutes,
  ...customerRoutes,
  ...adminRoutes,
  ...kdsRoutes,
  {
    path: '/:pathMatch(.*)*',
    name: 'not-found',
    component: () => import('../views/NotFoundView.vue'),
  },
]

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
})

installAuthGuard(router)

export default router
