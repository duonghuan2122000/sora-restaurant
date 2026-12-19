import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import CancellationsView from '@/views/admin/CancellationsView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/cancellations'
import { useAuthStore, type AuthBranch } from '@/stores/auth'

vi.mock('@/lib/cancellations', () => ({
  fetchCancellations: vi.fn<typeof lib.fetchCancellations>(),
}))
const fetchMock = vi.mocked(lib.fetchCancellations)
const branch: AuthBranch = { id: 2, code: 'sora-q1', name: 'Sora Q1', station: null }
const row: lib.Cancellation = {
  id: 1,
  item_name: 'Phở bò',
  table_name: 'B01',
  qty: 2,
  value: 100000,
  reason: 'Khách tự hủy',
  cancelled_by: null,
  cancelled_at: '2026-12-19 10:00',
  cooked: false,
}
const report: lib.CancellationReport = {
  branch_name: 'Sora Q1',
  page: 1,
  last_page: 2,
  lines: 51,
  qty: 60,
  value: 900000,
  items: [row],
}

async function mountView(branches: AuthBranch[] = [branch]) {
  setActivePinia(createPinia())
  useAuthStore().user = { id: 1, name: 'U', email: null, phone: null, role: 'manager', branches }
  const w = mount(CancellationsView)
  await flushPromises()
  return w
}

describe('CancellationsView', () => {
  it('chưa chọn chi nhánh → không gọi API', async () => {
    fetchMock.mockClear()
    const w = await mountView([])
    expect(w.find('[data-testid="no-branch"]').exists()).toBe(true)
    expect(fetchMock).not.toHaveBeenCalled()
  })

  it('hiện tổng và dòng hủy', async () => {
    fetchMock.mockResolvedValue(report)
    const w = await mountView()
    expect(w.get('[data-testid="totals"]').text()).toContain('900.000 đ')
    const text = w.get('[data-testid="cancel-row"]').text()
    expect(text).toContain('Phở bò')
    expect(text).toContain('Khách')
    expect(text).toContain('100.000 đ')
  })

  it('đổi ngày khi đang ở trang 2 → về trang 1, gọi một lần', async () => {
    fetchMock.mockResolvedValue(report)
    const w = await mountView()
    await w.get('[data-testid="next"]').trigger('click')
    await flushPromises()
    expect(fetchMock).toHaveBeenLastCalledWith(2, expect.objectContaining({ page: 2 }))
    fetchMock.mockClear()
    await w.get('[data-testid="from"]').setValue('2026-12-01')
    await w.get('[data-testid="to"]').setValue('2026-12-10')
    await flushPromises()
    expect(fetchMock).toHaveBeenLastCalledWith(2, { from: '2026-12-01', to: '2026-12-10', page: 1 })
  })

  it('lỗi API → hiện thông báo', async () => {
    fetchMock.mockRejectedValue(new ApiError(403, 'Không có quyền.'))
    const w = await mountView()
    expect(w.get('[role="alert"]').text()).toContain('Không có quyền.')
  })
})
