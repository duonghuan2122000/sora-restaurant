import type { RouteRecordRaw } from 'vue-router'

/** Màn đăng nhập nội bộ; người đã đăng nhập bị chuyển đi (xem guard.ts). */
export const authRoutes: RouteRecordRaw[] = [
  {
    path: '/login',
    name: 'login',
    meta: { guestOnly: true },
    component: () => import('../views/LoginView.vue'),
  },
]
