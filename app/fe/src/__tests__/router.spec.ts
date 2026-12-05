import { describe, expect, it } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { routes } from '@/router'
import { adminRoutes } from '@/router/admin'
import { customerRoutes } from '@/router/customer'
import { kdsRoutes } from '@/router/kds'

function makeRouter() {
  return createRouter({ history: createMemoryHistory(), routes })
}

describe('router theo bề mặt', () => {
  it('mỗi bề mặt có route dưới đúng tiền tố', () => {
    expect(customerRoutes.every((r) => r.path.startsWith('/m'))).toBe(true)
    expect(adminRoutes.every((r) => r.path.startsWith('/admin'))).toBe(true)
    expect(kdsRoutes.every((r) => r.path.startsWith('/kds'))).toBe(true)
  })

  it.each([
    ['/m', 'customer-home'],
    ['/admin', 'admin-home'],
    ['/kds', 'kds-home'],
    ['/', 'home'],
    ['/spike/auth', 'auth-spike'],
    ['/spike/echo', 'echo-spike'],
    ['/khong-co', 'not-found'],
  ])('%s -> %s', async (path, name) => {
    const router = makeRouter()
    await router.push(path)
    expect(router.currentRoute.value.name).toBe(name)
  })
})
