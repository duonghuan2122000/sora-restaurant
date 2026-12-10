import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import RevenueView from '@/views/admin/RevenueView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/revenue'
import { useAuthStore, type AuthBranch } from '@/stores/auth'

vi.mock('@/lib/revenue', async (orig) => {
  const actual = await orig<typeof import('@/lib/revenue')>()
  return { ...actual, fetchRevenue: vi.fn<typeof actual.fetchRevenue>() }
})
const fetchMock = vi.mocked(lib.fetchRevenue)
const branch: AuthBranch = { id: 2, code: 'sora-q1', name: 'Sora Q1', station: null }

async function mountView(branches: AuthBranch[] = [branch]) {
  setActivePinia(createPinia())
  useAuthStore().user = { id: 1, name: 'U', email: null, phone: null, role: 'manager', branches }
  const w = mount(RevenueView)
  await flushPromises()
  return w
}

const t = (revenue: number, sessions: number) => ({
  sessions,
  items: sessions * 2,
  revenue,
  avg_per_session: sessions ? revenue / sessions : 0,
})

describe('RevenueView', () => {
  it('chưa chọn chi nhánh → nhắc chọn, không gọi API', async () => {
    fetchMock.mockClear()
    const w = await mountView([])
    expect(w.find('[data-testid="no-branch"]').exists()).toBe(true)
    expect(fetchMock).not.toHaveBeenCalled()
  })

  it('hiện tổng và từng ngày', async () => {
    fetchMock.mockResolvedValue({
      branch_id: 2,
      group: 'day',
      from: '2026-12-08',
      to: '2026-12-09',
      days: [
        { date: '2026-12-08', ...t(0, 0) },
        { date: '2026-12-09', ...t(90000, 2) },
      ],
      totals: t(90000, 2),
    })
    const w = await mountView()
    expect(w.findAll('[data-testid="day-row"]')).toHaveLength(2)
    expect(w.get('[data-testid="totals"]').text()).toContain('90.000 đ')
    expect(w.findAll('[data-testid="day-row"]')[0]?.text()).toContain('08/12/2026')
  })

  it('đổi sang xem theo tuần → gọi lại API với group=week', async () => {
    fetchMock.mockClear()
    fetchMock.mockResolvedValue({
      branch_id: 2,
      group: 'week',
      from: '2026-12-01',
      to: '2026-12-09',
      days: [],
      totals: t(0, 0),
    })
    const w = await mountView()
    await w.get('[data-testid="group"]').setValue('week')
    await flushPromises()
    expect(fetchMock).toHaveBeenLastCalledWith(2, expect.any(String), expect.any(String), 'week')
    expect(w.text()).toContain('Tuần từ')
  })

  it('lỗi API → hiện thông báo', async () => {
    fetchMock.mockRejectedValue(new ApiError(403, 'Không có quyền.'))
    const w = await mountView()
    expect(w.get('[role="alert"]').text()).toContain('Không có quyền.')
  })
})
