import { defineStore } from 'pinia'
import { ref } from 'vue'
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

export const useAuthStore = defineStore('auth', () => {
  const user = ref<AuthUser | null>(null)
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
    user.value = await web<AuthUser>('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ login, password }),
    })
    ready.value = true
  }

  /** Xóa sạch thông tin phiên trong ứng dụng. */
  function clear() {
    user.value = null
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

  return { user, ready, init, fetchUser, login, logout, clear }
})
