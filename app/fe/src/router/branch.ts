import type { RouteRecordRaw } from 'vue-router'

/** Màn chọn chi nhánh làm việc (A-06); cần đăng nhập nhưng không bắt buộc đã chọn chi nhánh. */
export const branchRoutes: RouteRecordRaw[] = [
  {
    path: '/chon-chi-nhanh',
    name: 'branch-select',
    meta: { requiresAuth: true, branchOptional: true },
    component: () => import('../views/BranchSelectView.vue'),
  },
]
