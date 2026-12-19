import type { RouteRecordRaw } from 'vue-router'

/** Bề mặt khách (quét QR tại bàn): mọi đường dẫn dưới `/m`, dùng chung CustomerLayout. */
export const customerRoutes: RouteRecordRaw[] = [
  {
    path: '/m',
    component: () => import('../layouts/CustomerLayout.vue'),
    children: [
      {
        path: 't/:token',
        name: 'customer-scan',
        component: () => import('../views/customer/ScanView.vue'),
      },
      {
        path: 'b/:branchCode',
        name: 'customer-branch-menu',
        component: () => import('../views/customer/BranchMenuView.vue'),
      },
      {
        path: 'cart',
        name: 'customer-cart',
        component: () => import('../views/customer/CartView.vue'),
      },
      {
        path: 'confirm',
        name: 'customer-confirm',
        component: () => import('../views/customer/ConfirmView.vue'),
      },
      {
        path: 'orders',
        name: 'customer-orders',
        component: () => import('../views/customer/OrdersView.vue'),
      },
      {
        path: '',
        name: 'customer-home',
        component: () => import('../views/placeholder/CustomerHomeView.vue'),
      },
    ],
  },
]
