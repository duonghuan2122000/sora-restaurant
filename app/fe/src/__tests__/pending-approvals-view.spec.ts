import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import PendingApprovalsView from '@/views/admin/PendingApprovalsView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/ownItems'
import { useAuthStore, type AuthBranch } from '@/stores/auth'

vi.mock('@/lib/ownItems', () => ({
  fetchOwnItems: vi.fn<typeof lib.fetchOwnItems>(),
  approveOwnItem: vi.fn<typeof lib.approveOwnItem>(),
  rejectOwnItem: vi.fn<typeof lib.rejectOwnItem>(),
}))
const fetchMock = vi.mocked(lib.fetchOwnItems)
const approveMock = vi.mocked(lib.approveOwnItem)
const rejectMock = vi.mocked(lib.rejectOwnItem)
const branch: AuthBranch = { id: 2, code: 'sora-q1', name: 'Sora Q1', station: null }
const mk = (id: number, status: lib.OwnItem['approval_status']): lib.OwnItem => ({
  id,
  name: `Món ${id}`,
  price: 50000,
  description: null,
  approval_status: status,
  reject_reason: null,
  category_id: 1,
  compare_price: null,
  image_url: null,
  labels: [],
  station: 'kitchen',
  status: 'on_sale',
  time_from: null,
  time_to: null,
  sort: id,
})

async function mountView(branches: AuthBranch[] = [branch]) {
  setActivePinia(createPinia())
  useAuthStore().user = { id: 1, name: 'U', email: null, phone: null, role: 'owner', branches }
  const w = mount(PendingApprovalsView)
  await flushPromises()
  return w
}

describe('PendingApprovalsView', () => {
  it('chưa chọn chi nhánh → không gọi API', async () => {
    fetchMock.mockClear()
    const w = await mountView([])
    expect(w.find('[data-testid="no-branch"]').exists()).toBe(true)
    expect(fetchMock).not.toHaveBeenCalled()
  })

  it('chỉ hiện món pending; duyệt xong thì dòng biến mất', async () => {
    fetchMock.mockResolvedValue([mk(1, 'pending'), mk(2, 'draft'), mk(3, 'approved')])
    approveMock.mockResolvedValue(mk(1, 'approved'))
    const w = await mountView()
    expect(w.findAll('[data-testid="pending-row"]')).toHaveLength(1)
    await w.get('[data-testid="approve"]').trigger('click')
    await flushPromises()
    expect(approveMock).toHaveBeenCalledWith(2, 1)
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('từ chối bắt buộc lý do rồi gửi lý do đã trim', async () => {
    fetchMock.mockResolvedValue([mk(1, 'pending')])
    rejectMock.mockResolvedValue(mk(1, 'rejected'))
    const w = await mountView()
    await w.get('[data-testid="reject"]').trigger('click')
    expect(w.get('[data-testid="confirm-reject"]').attributes('disabled')).toBeDefined()
    await w.get('[data-testid="reason"]').setValue('  Giá cao  ')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(rejectMock).toHaveBeenCalledWith(2, 1, 'Giá cao')
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('409 → báo lỗi và tải lại danh sách', async () => {
    fetchMock.mockResolvedValue([mk(1, 'pending')])
    approveMock.mockRejectedValue(
      new ApiError(409, 'Chỉ duyệt hoặc từ chối được món đang Chờ duyệt.', {
        code: 'item_not_pending',
      }),
    )
    const w = await mountView()
    fetchMock.mockClear()
    await w.get('[data-testid="approve"]').trigger('click')
    await flushPromises()
    expect(fetchMock).toHaveBeenCalledTimes(1)
  })
})
