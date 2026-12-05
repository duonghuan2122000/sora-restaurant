import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { routes } from '@/router'
import { installAuthGuard } from '@/router/guard'
import BranchSwitcher from '@/components/BranchSwitcher.vue'
import BranchSelectView from '@/views/BranchSelectView.vue'
import { useAuthStore, type AuthUser } from '@/stores/auth'

const b1 = { id: 1, code: 'Q1', name: 'Quận 1', station: null }
const b2 = { id: 2, code: 'Q3', name: 'Quận 3', station: null }

function user(role: AuthUser['role'], branches: AuthUser['branches']): AuthUser {
  return { id: 1, name: 'A', email: 'a@sora.test', phone: null, role, branches }
}

function makeRouter() {
  const router = createRouter({ history: createMemoryHistory(), routes })
  installAuthGuard(router)
  return router
}

function setup(u: AuthUser) {
  const auth = useAuthStore()
  auth.user = u
  auth.ready = true
  return auth
}

describe('chọn chi nhánh làm việc', () => {
  beforeEach(() => {
    sessionStorage.clear()
    setActivePinia(createPinia())
  })
  afterEach(() => vi.unstubAllGlobals())

  it('một chi nhánh: tự chọn, không cần chọn', () => {
    const auth = setup(user('staff', [b1]))
    expect(auth.currentBranch?.id).toBe(1)
    expect(auth.needsBranch).toBe(false)
  })

  it('nhiều chi nhánh: cần chọn, chọn xong lưu và giữ khi tải lại', () => {
    const auth = setup(user('manager', [b1, b2]))
    expect(auth.needsBranch).toBe(true)
    auth.selectBranch(2)
    expect(auth.currentBranch?.id).toBe(2)
    setActivePinia(createPinia())
    const again = setup(user('manager', [b1, b2]))
    expect(again.currentBranch?.id).toBe(2)
  })

  it('bỏ qua id không được giao; bỏ lựa chọn cũ không còn trong danh sách', () => {
    const auth = setup(user('manager', [b1, b2]))
    auth.selectBranch(99)
    expect(auth.currentBranch).toBeNull()
    auth.selectBranch(2)
    auth.user = user('manager', [b1, { ...b2, id: 3 }])
    expect(auth.currentBranch).toBeNull()
  })

  it('clear() xóa lựa chọn', () => {
    const auth = setup(user('manager', [b1, b2]))
    auth.selectBranch(1)
    auth.clear()
    expect(auth.branchId).toBeNull()
    expect(sessionStorage.getItem('sora-work-branch')).toBeNull()
  })

  it('chủ chuỗi không bị bắt buộc chọn', () => {
    expect(setup(user('owner', [])).needsBranch).toBe(false)
  })

  it('guard: chưa chọn chi nhánh bị chuyển tới màn chọn kèm redirect, chọn xong vào đúng trang', async () => {
    setup(user('manager', [b1, b2]))
    const router = makeRouter()
    await router.push('/admin')
    expect(router.currentRoute.value.name).toBe('branch-select')
    expect(router.currentRoute.value.query.redirect).toBe('/admin')
    useAuthStore().selectBranch(1)
    await router.push('/admin')
    expect(router.currentRoute.value.name).toBe('admin-home')
  })

  it('guard: không có chi nhánh vẫn ở màn chọn và thấy thông báo', async () => {
    setup(user('staff', []))
    const router = makeRouter()
    await router.push('/kds')
    expect(router.currentRoute.value.name).toBe('branch-select')
    await router.isReady()
    const w = mount(BranchSelectView, { global: { plugins: [router] } })
    expect(w.get('[data-testid="no-branch"]').text()).toContain('chưa được giao chi nhánh')
  })

  it('màn chọn: bấm chi nhánh thì lưu và chuyển về redirect', async () => {
    const auth = setup(user('manager', [b1, b2]))
    const router = makeRouter()
    await router.push('/admin')
    const w = mount(BranchSelectView, { global: { plugins: [router] } })
    const options = w.findAll('[data-testid="branch-option"]')
    expect(options).toHaveLength(2)
    await options[1]?.trigger('click')
    await vi.waitFor(() => expect(router.currentRoute.value.name).toBe('admin-home'))
    expect(auth.currentBranch?.id).toBe(2)
  })

  it('thanh trên: nhiều chi nhánh thì đổi được; một chi nhánh chỉ hiện tên', async () => {
    const auth = setup(user('manager', [b1, b2]))
    auth.selectBranch(1)
    const w = mount(BranchSwitcher)
    const select = w.get('[data-testid="branch-select"]')
    await select.setValue('2')
    expect(auth.currentBranch?.id).toBe(2)

    setActivePinia(createPinia())
    setup(user('staff', [b1]))
    const one = mount(BranchSwitcher)
    expect(one.find('[data-testid="branch-select"]').exists()).toBe(false)
    expect(one.get('[data-testid="branch-name"]').text()).toBe('Quận 1')
  })
})
