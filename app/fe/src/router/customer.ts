import type { RouteRecordRaw } from 'vue-router'

/** Bề mặt khách (quét QR tại bàn): mọi đường dẫn dưới `/m`, dùng chung CustomerLayout. */
export const customerRoutes: RouteRecordRaw[] = [
  {
    path: '/m',
    component: () => import('../layouts/CustomerLayout.vue'),
    children: [
      {
        path: '',
        name: 'customer-home',
        component: () => import('../views/placeholder/CustomerHomeView.vue'),
      },
    ],
  },
]
