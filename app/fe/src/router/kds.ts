import type { RouteRecordRaw } from 'vue-router'

/** Bề mặt bếp (KDS): mọi đường dẫn dưới `/kds`, dùng chung layout toàn màn hình nền tối. */
export const kdsRoutes: RouteRecordRaw[] = [
  {
    path: '/kds',
    meta: { requiresAuth: true },
    component: () => import('../layouts/KdsLayout.vue'),
    children: [
      {
        path: '',
        name: 'kds-home',
        component: () => import('../views/placeholder/KdsHomeView.vue'),
      },
    ],
  },
]
