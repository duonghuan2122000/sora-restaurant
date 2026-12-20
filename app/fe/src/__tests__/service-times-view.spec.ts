import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import ServiceTimesView from '@/views/admin/ServiceTimesView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/serviceTimes'
import { useAuthStore, type AuthBranch } from '@/stores/auth'

vi.mock('@/lib/serviceTimes', async (original) => ({
  ...(await original<typeof lib>()),
  fetchServiceTimes: vi.fn<typeof lib.fetchServiceTimes>(),
}))
const fetchMock = vi.mocked(lib.fetchServiceTimes)
const branch: AuthBranch = { id: 2, code: 'sora-q1', name: 'Sora Q1', station: null }
const report: lib.ServiceTimeReport = {
  branch_name: 'Sora Q1',
  lines: 3,
  confirm: { seconds: 45, lines: 3 },
  prepare: { seconds: 750, lines: 2 },
  serve: { seconds: null, lines: 0 },
  total: { seconds: 740, lines: 3 },
}

async function mountView(branches: AuthBranch[] = [branch]) {
  setActivePinia(createPinia())
  useAuthStore().user = { id: 1, name: 'U', email: null, phone: null, role: 'manager', branches }
  const w = mount(ServiceTimesView)
  await flushPromises()
  return w
}

describe('ServiceTimesView', () => {
  it('chưa chọn chi nhánh → không gọi API', async () => {
    fetchMock.mockClear()
    const w = await mountView([])
    expect(w.find('[data-testid="no-branch"]').exists()).toBe(true)
    expect(fetchMock).not.toHaveBeenCalled()
  })

  it('hiện 4 chặng, đổi ngày thì tải lại', async () => {
    fetchMock.mockResolvedValue(report)
    const w = await mountView()
    expect(w.get('[data-testid="confirm"]').text()).toContain('45 giây')
    expect(w.get('[data-testid="prepare"]').text()).toContain('12 phút 30 giây')
    expect(w.get('[data-testid="serve"]').text()).toContain('—')
    expect(w.get('[data-testid="total"]').text()).toContain('12 phút 20 giây')
    await w.get('[data-testid="from"]').setValue('2026-12-01')
    expect(fetchMock).toHaveBeenLastCalledWith(2, expect.objectContaining({ from: '2026-12-01' }))
  })

  it('không có dữ liệu → thông báo trống; lỗi API → thông báo lỗi', async () => {
    fetchMock.mockResolvedValue({ ...report, lines: 0 })
    expect((await mountView()).find('[data-testid="empty"]').exists()).toBe(true)
    fetchMock.mockRejectedValue(new ApiError(403, 'Không có quyền.'))
    expect((await mountView()).get('[role="alert"]').text()).toContain('Không có quyền.')
  })
})
