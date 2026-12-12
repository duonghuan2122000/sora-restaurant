import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import TableSessionsView from '@/views/admin/TableSessionsView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/tableSessions'
import { useAuthStore } from '@/stores/auth'

vi.mock('@/lib/tableSessions', async (orig) => {
  const actual = await orig<typeof import('@/lib/tableSessions')>()
  return {
    ...actual,
    fetchSessions: vi.fn<typeof actual.fetchSessions>(),
    closeSession: vi.fn<typeof actual.closeSession>(),
    reopenSession: vi.fn<typeof actual.reopenSession>(),
  }
})

const open: lib.TableSession = {
  id: 1, table_name: 'B01', status: 'open', opened_at: '2026-12-12T10:00:00Z', closed_at: null, items_total: 90000,
}
const closedNow = (): lib.TableSession => ({
  ...open, id: 2, table_name: 'B02', status: 'closed', closed_at: new Date().toISOString(),
})

async function mountView(role: 'staff' | 'manager', list: lib.TableSession[]) {
  setActivePinia(createPinia())
  vi.mocked(lib.fetchSessions).mockResolvedValue(list)
  useAuthStore().user = {
    id: 1, name: 'U', email: null, phone: null, role,
    branches: [{ id: 2, code: 'q1', name: 'Q1', station: null }],
  }
  const w = mount(TableSessionsView)
  await flushPromises()
  return w
}

describe('canReopen', () => {
  const now = Date.parse('2026-12-12T10:10:00Z')
  const s = { ...open, status: 'closed' as const, closed_at: '2026-12-12T10:00:00Z' }
  it('trong 10 phút + manager → được', () => expect(lib.canReopen(s, 'manager', now)).toBe(true))
  it('quá 10 phút → không', () => expect(lib.canReopen(s, 'manager', now + 1)).toBe(false))
  it('staff → không', () => expect(lib.canReopen(s, 'staff', now)).toBe(false))
})

describe('TableSessionsView', () => {
  it('đóng bàn cần xác nhận rồi cập nhật dòng', async () => {
    const w = await mountView('staff', [open])
    vi.mocked(lib.closeSession).mockResolvedValue({ ...open, status: 'closed', closed_at: new Date().toISOString() })
    await w.find('[data-testid="close"]').trigger('click')
    expect(lib.closeSession).not.toHaveBeenCalled()
    await w.find('[data-testid="confirm-close"]').trigger('click')
    await flushPromises()
    expect(lib.closeSession).toHaveBeenCalledWith(2, 1)
    expect(w.text()).toContain('Đã đóng')
  })

  it('còn món chưa phục vụ → hiện lỗi, giữ phiên mở', async () => {
    const w = await mountView('staff', [open])
    vi.mocked(lib.closeSession).mockRejectedValue(
      new ApiError(409, 'Còn món chờ xác nhận hoặc đang làm.', { code: 'session_has_pending_items' }),
    )
    await w.find('[data-testid="close"]').trigger('click')
    await w.find('[data-testid="confirm-close"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="problem"]').text()).toContain('Còn món')
    expect(w.text()).toContain('Đang mở')
  })

  it('staff không thấy nút Mở lại; manager thấy và mở được', async () => {
    let w = await mountView('staff', [closedNow()])
    expect(w.find('[data-testid="reopen"]').exists()).toBe(false)
    w = await mountView('manager', [closedNow()])
    vi.mocked(lib.reopenSession).mockResolvedValue({ ...open, id: 2, table_name: 'B02' })
    await w.find('[data-testid="reopen"]').trigger('click')
    await flushPromises()
    expect(lib.reopenSession).toHaveBeenCalledWith(2, 2)
    expect(w.text()).toContain('Đang mở')
  })
})
