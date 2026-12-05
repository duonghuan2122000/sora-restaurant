import type { RouteRecordRaw } from 'vue-router'

/** Bề mặt khách (quét QR tại bàn): mọi đường dẫn dưới `/m`. */
export const customerRoutes: RouteRecordRaw[] = [
  {
    path: '/m',
    name: 'customer-home',
    component: () => import('../views/placeholder/CustomerHomeView.vue'),
  },
]
