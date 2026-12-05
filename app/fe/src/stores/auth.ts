import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { ApiError, web } from '@/lib/api'

export interface AuthBranch {
  id: number
  code: string
  name: string
  station: string | null
}

export type AuthRole = 'owner' | 'manager' | 'staff' | 'kitchen'

export interface AuthUser {
  id: number
  name: string
  email: string | null
  phone: string | null
  role: AuthRole
  branches: AuthBranch[]
}

const BRANCH_KEY = 'sora-work-branch'

function readBranchId(): number | null {
  try {
    const raw = sessionStorage.getItem(BRANCH_KEY)
    return raw === null ? null : Number(raw) || null
  } catch {
    return null
  }
}

function writeBranchId(id: number | null) {
  try {
    if (id === null) sessionStorage.removeItem(BRANCH_KEY)
    else sessionStorage.setItem(BRANCH_KEY, String(id))
  } catch {
    // Bộ nhớ phiên không dùng được: chỉ giữ trong bộ nhớ.
  }
}

export const useAuthStore = defineStore('auth', () => {
  const user = ref<AuthUser | null>(null)
  /** Id chi nhánh đang làm việc (A-06), lưu theo phiên trình duyệt. */
  const branchId = ref<number | null>(readBranchId())
  const branches = computed(() => user.value?.branches ?? [])
  /** Chi nhánh đang làm việc: đã chọn và còn được giao, hoặc chi nhánh duy nhất. */
  const currentBranch = computed<AuthBranch | null>(() => {
    const list = branches.value
    if (list.length === 1) return list[0] ?? null
    return list.find((b) => b.id === branchId.value) ?? null
  })
  /** Phải chọn chi nhánh trước khi vào trang vận hành (chủ chuỗi không bị bắt buộc). */
  const needsBranch = computed(
    () => user.value !== null && user.value.role !== 'owner' && currentBranch.value === null,
  )

  /** Chọn chi nhánh làm việc; bỏ qua id không thuộc danh sách được giao. */
  function selectBranch(id: number) {
    if (!branches.value.some((b) => b.id === id)) return
    branchId.value = id
    writeBranchId(id)
  }
  /** Đã hỏi máy chủ xem có phiên đăng nhập chưa (khôi phục sau khi tải lại trang). */
  const ready = ref(false)
  let pending: Promise<void> | null = null

  async function fetchUser() {
    try {
      user.value = await web<AuthUser>('/auth/me')
    } catch (error) {
      if (error instanceof ApiError && error.status === 401) user.value = null
      else throw error
    }
  }

  /** Khôi phục phiên một lần; lỗi mạng không đánh dấu `ready` để lần sau thử lại. */
  function init(): Promise<void> {
    if (ready.value) return Promise.resolve()
    pending ??= fetchUser()
      .then(() => {
        ready.value = true
      })
      .finally(() => {
        pending = null
      })
    return pending
  }

  async function login(login: string, password: string) {
    await web<void>('/auth/csrf')
    // Đăng nhập mới luôn chọn lại chi nhánh.
    branchId.value = null
    writeBranchId(null)
    user.value = await web<AuthUser>('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ login, password }),
    })
    ready.value = true
  }

  /** Xóa sạch thông tin phiên trong ứng dụng. */
  function clear() {
    user.value = null
    branchId.value = null
    writeBranchId(null)
    ready.value = true
  }

  /** Luôn xóa store, kể cả khi máy chủ lỗi hoặc mất mạng. */
  async function logout() {
    try {
      await web<void>('/auth/logout', { method: 'POST' })
    } finally {
      clear()
    }
  }

  return {
    user,
    branchId,
    branches,
    currentBranch,
    needsBranch,
    selectBranch,
    ready, init, fetchUser, login, logout, clear }
})
