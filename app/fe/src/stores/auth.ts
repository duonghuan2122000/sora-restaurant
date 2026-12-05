import { defineStore } from 'pinia'
import { ref } from 'vue'
import { ApiError, web } from '@/lib/api'

export interface AuthUser {
  id: number
  name: string
  email: string
}

export const useAuthStore = defineStore('auth', () => {
  const user = ref<AuthUser | null>(null)

  async function fetchUser() {
    try {
      user.value = await web<AuthUser>('/auth/me')
    } catch (error) {
      if (error instanceof ApiError && error.status === 401) user.value = null
      else throw error
    }
  }

  async function login(email: string, password: string) {
    await web<void>('/auth/csrf')
    user.value = await web<AuthUser>('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email, password }),
    })
  }

  async function logout() {
    await web<void>('/auth/logout', { method: 'POST' })
    user.value = null
  }

  return { user, fetchUser, login, logout }
})
