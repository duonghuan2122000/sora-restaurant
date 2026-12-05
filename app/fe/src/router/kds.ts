import type { RouteRecordRaw } from 'vue-router'

/** Bề mặt bếp (KDS): mọi đường dẫn dưới `/kds`. */
export const kdsRoutes: RouteRecordRaw[] = [
  {
    path: '/kds',
    name: 'kds-home',
    component: () => import('../views/placeholder/KdsHomeView.vue'),
  },
]
