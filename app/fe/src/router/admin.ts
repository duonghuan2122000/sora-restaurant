import type { RouteRecordRaw } from 'vue-router'

/** Bề mặt quản trị (owner/manager/staff): mọi đường dẫn dưới `/admin`, nằm trong AdminLayout. */
export const adminRoutes: RouteRecordRaw[] = [
  {
    path: '/admin',
    meta: { requiresAuth: true },
    component: () => import('../components/admin/AdminLayout.vue'),
    children: [
      {
        path: '',
        name: 'admin-home',
        component: () => import('../views/placeholder/AdminHomeView.vue'),
      },
      {
        path: 'brand',
        name: 'admin-brand',
        meta: { ownerOnly: true },
        component: () => import('../views/admin/BrandView.vue'),
      },
      {
        path: 'menu/pending-approvals',
        name: 'admin-pending-approvals',
        meta: { ownerOnly: true },
        component: () => import('../views/admin/PendingApprovalsView.vue'),
      },
      {
        path: 'menu/own-items',
        name: 'admin-own-items',
        meta: { managementOnly: true },
        component: () => import('../views/admin/OwnItemsView.vue'),
      },
      {
        path: 'menu/categories',
        name: 'admin-menu-categories',
        meta: { ownerOnly: true },
        component: () => import('../views/admin/CategoryListView.vue'),
      },
      {
        path: 'menu/option-groups',
        name: 'admin-menu-option-groups',
        meta: { ownerOnly: true },
        component: () => import('../views/admin/OptionGroupListView.vue'),
      },
      {
        path: 'menu/items',
        name: 'admin-menu-items',
        meta: { ownerOnly: true },
        component: () => import('../views/admin/MenuItemListView.vue'),
      },
      {
        path: 'menu/bulk-price',
        name: 'admin-bulk-price',
        meta: { ownerOnly: true },
        component: () => import('../views/admin/BulkPriceView.vue'),
      },
      {
        path: 'menu/branch',
        name: 'admin-branch-menu',
        meta: { managementOnly: true },
        component: () => import('../views/admin/BranchMenuView.vue'),
      },
      {
        path: 'table-map',
        name: 'admin-table-map',
        component: () => import('../views/admin/TableMapView.vue'),
      },
      {
        path: 'table-sessions',
        name: 'admin-table-sessions',
        component: () => import('../views/admin/TableSessionsView.vue'),
      },
      {
        path: 'sessions/:id/order',
        name: 'admin-session-order',
        component: () => import('../views/admin/SessionOrderView.vue'),
      },
      {
        path: 'orders',
        name: 'admin-orders',
        component: () => import('../views/admin/PendingBatchesView.vue'),
      },
      {
        path: 'ready',
        name: 'admin-ready',
        component: () => import('../views/admin/ReadyItemsView.vue'),
      },
      {
        path: 'service-requests',
        name: 'admin-service-requests',
        component: () => import('../views/admin/ServiceRequestsView.vue'),
      },
      {
        path: 'sold-out',
        name: 'admin-sold-out',
        component: () => import('../views/admin/SoldOutView.vue'),
      },
      {
        path: 'branches',
        name: 'admin-branches',
        meta: { managementOnly: true },
        component: () => import('../views/admin/BranchListView.vue'),
      },
      {
        path: 'areas',
        name: 'admin-areas',
        meta: { managementOnly: true },
        component: () => import('../views/admin/AreaListView.vue'),
      },
      {
        path: 'tables',
        name: 'admin-tables',
        meta: { managementOnly: true },
        component: () => import('../views/admin/TableListView.vue'),
      },
      {
        path: 'reports',
        name: 'admin-reports',
        meta: { managementOnly: true },
        component: () => import('../views/admin/RevenueView.vue'),
      },
      {
        path: 'reports/chain',
        name: 'admin-chain-revenue',
        meta: { ownerOnly: true },
        component: () => import('../views/admin/ChainRevenueView.vue'),
      },
      {
        path: 'reports/top-items',
        name: 'admin-top-items',
        meta: { managementOnly: true },
        component: () => import('../views/admin/TopItemsView.vue'),
      },
      {
        path: 'reports/cancellations',
        name: 'admin-cancellations',
        meta: { managementOnly: true },
        component: () => import('../views/admin/CancellationsView.vue'),
      },
      {
        path: 'reports/service-times',
        name: 'admin-service-times',
        meta: { managementOnly: true },
        component: () => import('../views/admin/ServiceTimesView.vue'),
      },
      {
        path: 'staff',
        name: 'admin-staff',
        meta: { managementOnly: true },
        component: () => import('../views/admin/StaffListView.vue'),
      },
    ],
  },
]
