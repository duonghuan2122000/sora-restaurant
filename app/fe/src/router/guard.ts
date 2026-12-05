import type { Router } from 'vue-router'
import { useAuthStore, type AuthUser } from '@/stores/auth'

/** Chỉ nhận đường dẫn nội bộ (bắt đầu bằng một dấu `/`), không phải `/login`. */
export function safeRedirect(value: unknown): string | null {
  if (typeof value !== 'string') return null
  if (!value.startsWith('/') || value.startsWith('//') || value.includes('\\')) return null
  if (value === '/login' || value.startsWith('/login?')) return null
  return value
}

/** Trang chủ sau đăng nhập: bếp vào KDS, vai trò khác vào quản trị. */
export function homeFor(user: AuthUser): string {
  return user.role === 'kitchen' ? '/kds' : '/admin'
}

export function branchLocation(redirect: string) {
  return { name: 'branch-select', query: { redirect } }
}

export function loginLocation(redirect: string) {
  return { name: 'login', query: { redirect } }
}

export function installAuthGuard(router: Router) {
  router.beforeEach(async (to) => {
    const needsAuth = to.matched.some((r) => r.meta.requiresAuth)
    const guestOnly = to.matched.some((r) => r.meta.guestOnly)
    if (!needsAuth && !guestOnly) return true

    const auth = useAuthStore()
    try {
      await auth.init()
    } catch {
      // Không hỏi được máy chủ: coi như chưa đăng nhập, màn đăng nhập sẽ báo lỗi khi gửi.
    }

    if (needsAuth && !auth.user) return loginLocation(to.fullPath)
    if (guestOnly && auth.user) return safeRedirect(to.query.redirect) ?? homeFor(auth.user)
    if (needsAuth && auth.user) {
      if (to.matched.some((r) => r.meta.ownerOnly) && auth.user.role !== 'owner') return '/admin'
      if (
        to.matched.some((r) => r.meta.managementOnly) &&
        !['owner', 'manager'].includes(auth.user.role)
      ) {
        return '/admin'
      }
      const optional = to.matched.some((r) => r.meta.branchOptional)
      if (!optional && auth.needsBranch) return branchLocation(to.fullPath)
      if (to.name === 'branch-select' && !auth.needsBranch && auth.branches.length < 2) {
        return safeRedirect(to.query.redirect) ?? homeFor(auth.user)
      }
    }
    return true
  })
}
