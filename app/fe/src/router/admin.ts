import type { RouteRecordRaw } from 'vue-router'

/** Bề mặt quản trị (owner/manager/staff): mọi đường dẫn dưới `/admin`. */
export const adminRoutes: RouteRecordRaw[] = [
  {
    path: '/admin',
    name: 'admin-home',
    component: () => import('../views/placeholder/AdminHomeView.vue'),
  },
]
