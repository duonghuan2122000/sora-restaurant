import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import BranchListView from '@/views/admin/BranchListView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/branches'
import { useAuthStore, type AuthRole } from '@/stores/auth'

vi.mock('@/lib/branches', async (orig) => {
  const actual = await orig<typeof import('@/lib/branches')>()
  return { ...actual, fetchBranchList: vi.fn<typeof actual.fetchBranchList>(),
    pauseBranch: vi.fn<typeof actual.pauseBranch>(),
    reopenBranch: vi.fn<typeof actual.reopenBranch>(),
  }
})
const fetchMock = vi.mocked(lib.fetchBranchList)

const mk = (id: number, code: string, name: string): lib.Branch => ({
  id,
  code,
  name,
  address: id === 1 ? '1 Lê Lợi' : null,
  phone: null,
  status: 'active',
  ordering_enabled: true,
  auto_confirm: false,
  kitchen_alert_minutes: 15,
})

async function mountAs(role: AuthRole) {
  setActivePinia(createPinia())
  useAuthStore().user = { id: 1, name: 'U', email: null, phone: null, role, branches: [] }
  const w = mount(BranchListView)
  await flushPromises()
  return w
}

describe('BranchListView', () => {
  beforeEach(() => {
    fetchMock.mockReset()
    fetchMock.mockResolvedValue([mk(2, 'sora-q3', 'Sora Q3'), mk(1, 'sora-q1', 'Sora Q1')])
  })

  it('hiện danh sách sắp theo tên với mã, địa chỉ, trạng thái', async () => {
    const w = await mountAs('owner')
    const rows = w.findAll('[data-testid=branch-row]')
    expect(rows).toHaveLength(2)
    expect(rows[0]!.text()).toContain('Sora Q1')
    expect(rows[0]!.text()).toContain('sora-q1')
    expect(rows[0]!.text()).toContain('1 Lê Lợi')
    expect(rows[0]!.text()).toContain('Đang hoạt động')
  })

  it('Owner thấy nút Thêm/Sửa; Manager thì không', async () => {
    const owner = await mountAs('owner')
    expect(owner.text()).toContain('Thêm chi nhánh')
    expect(owner.findAll('button').filter((b) => b.text() === 'Sửa')).toHaveLength(2)
    const manager = await mountAs('manager')
    expect(manager.text()).not.toContain('Thêm chi nhánh')
    expect(manager.findAll('button').filter((b) => b.text() === 'Sửa')).toHaveLength(0)
  })

  it('danh sách rỗng', async () => {
    fetchMock.mockResolvedValue([])
    const w = await mountAs('owner')
    expect(w.find('[data-testid=empty]').exists()).toBe(true)
  })

  it('lỗi tải → thông báo và thử lại được', async () => {
    fetchMock.mockRejectedValueOnce(new ApiError(500, 'Máy chủ lỗi.', { code: 'server_error' }))
    const w = await mountAs('owner')
    expect(w.find('[role=alert]').text()).toContain('Máy chủ lỗi.')
    await w.findAll('button').find((b) => b.text() === 'Thử lại')!.trigger('click')
    await flushPromises()
    expect(w.findAll('[data-testid=branch-row]')).toHaveLength(2)
  })

  it('bấm Thêm mở form; lưu xong đóng và tải lại', async () => {
    const w = await mountAs('owner')
    await w.findAll('button').find((b) => b.text() === 'Thêm chi nhánh')!.trigger('click')
    expect(w.find('[role=dialog]').exists()).toBe(true)
    await w.findComponent({ name: 'BranchFormDialog' }).vm.$emit('saved', mk(3, 'sora-q9', 'Q9'))
    await flushPromises()
    expect(w.find('[role=dialog]').exists()).toBe(false)
    expect(w.text()).toContain('Đã thêm chi nhánh.')
    expect(fetchMock).toHaveBeenCalledTimes(2)
  })

  it('owner tạm đóng chi nhánh; 409 hiện thông báo của máy chủ (B-09)', async () => {
    vi.spyOn(window, 'confirm').mockReturnValue(true)
    vi.mocked(lib.pauseBranch).mockRejectedValueOnce(new ApiError(409, 'Còn phiên bàn đang mở.', { code: 'conflict' }))
    const w = await mountAs('owner')
    const btn = w.find('[data-testid="toggle-status"]')
    expect(btn.text()).toBe('Tạm đóng')
    await btn.trigger('click')
    await flushPromises()
    expect(lib.pauseBranch).toHaveBeenCalledWith(1)
    expect(w.text()).toContain('Còn phiên bàn đang mở.')
  })

  it('manager không thấy nút tạm đóng', async () => {
    const w = await mountAs('manager')
    expect(w.find('[data-testid="toggle-status"]').exists()).toBe(false)
  })
})
