import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import TopItemsView from '@/views/admin/TopItemsView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/topItems'
import { useAuthStore, type AuthBranch } from '@/stores/auth'

vi.mock('@/lib/topItems', async (orig) => {
  const actual = await orig<typeof import('@/lib/topItems')>()
  return { ...actual, fetchTopItems: vi.fn<typeof actual.fetchTopItems>() }
})
vi.mock('@/lib/categories', () => ({
  fetchCategories: vi.fn<() => Promise<unknown>>().mockResolvedValue([{ id: 7, name: 'Món chính' }]),
}))
const fetchMock = vi.mocked(lib.fetchTopItems)
const branch: AuthBranch = { id: 2, code: 'sora-q1', name: 'Sora Q1', station: null }

async function mountView(branches: AuthBranch[] = [branch]) {
  setActivePinia(createPinia())
  useAuthStore().user = { id: 1, name: 'U', email: null, phone: null, role: 'manager', branches }
  const w = mount(TopItemsView)
  await flushPromises()
  return w
}

describe('TopItemsView', () => {
  it('chưa chọn chi nhánh → không gọi API', async () => {
    fetchMock.mockClear()
    const w = await mountView([])
    expect(w.find('[data-testid="no-branch"]').exists()).toBe(true)
    expect(fetchMock).not.toHaveBeenCalled()
  })

  it('hiện danh sách món', async () => {
    fetchMock.mockResolvedValue([
      { item_id: 1, name: 'Phở bò', category_id: 7, qty: 5, revenue: 250000 },
      { item_id: 2, name: 'Cà phê', category_id: 8, qty: 3, revenue: 90000 },
    ])
    const w = await mountView()
    const rows = w.findAll('[data-testid="item-row"]')
    expect(rows).toHaveLength(2)
    expect(rows[0]?.text()).toContain('Phở bò')
    expect(rows[0]?.text()).toContain('250.000 đ')
  })

  it('đổi sang bán ế + danh mục → gọi lại đúng tham số', async () => {
    fetchMock.mockResolvedValue([])
    const w = await mountView()
    await w.get('[data-testid="sort"]').setValue('worst')
    await w.get('[data-testid="category"]').setValue(7)
    await flushPromises()
    expect(fetchMock).toHaveBeenLastCalledWith(
      2,
      expect.objectContaining({ sort: 'worst', categoryId: 7 }),
    )
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('khung giờ sai → báo lỗi, không gọi API', async () => {
    fetchMock.mockResolvedValue([])
    const w = await mountView()
    await w.get('[data-testid="hour-from"]').setValue(20)
    await flushPromises()
    fetchMock.mockClear()
    await w.get('[data-testid="hour-to"]').setValue(10)
    await flushPromises()
    expect(w.get('[role="alert"]').text()).toContain('Khung giờ')
    expect(fetchMock).not.toHaveBeenCalled()
  })

  it('lỗi API → hiện thông báo', async () => {
    fetchMock.mockRejectedValue(new ApiError(403, 'Không có quyền.'))
    const w = await mountView()
    expect(w.get('[role="alert"]').text()).toContain('Không có quyền.')
  })
})
