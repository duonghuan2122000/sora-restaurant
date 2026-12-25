import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import ServiceRequestsView from '@/views/admin/ServiceRequestsView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/serviceRequests'
import { useAuthStore } from '@/stores/auth'
import { useAlertSound } from '@/composables/useAlertSound'
import { emit } from './fixtures/echo'

const beepStart = vi.fn<() => void>()

class FakeAudioContext {
  currentTime = 0
  destination = {}
  resume = vi.fn<() => Promise<void>>(() => Promise.resolve())
  createGain = () => ({ gain: { value: 0 }, connect: () => {} })
  createOscillator = () => ({ frequency: { value: 0 }, connect: () => {}, start: beepStart, stop: () => {} })
}

vi.mock('@/lib/echo', () => import('./fixtures/echo'))

vi.mock('@/lib/serviceRequests', async (orig) => {
  const actual = await orig<typeof import('@/lib/serviceRequests')>()
  return {
    ...actual,
    fetchServiceRequests: vi.fn<typeof actual.fetchServiceRequests>(),
    acknowledgeServiceRequest: vi.fn<typeof actual.acknowledgeServiceRequest>(),
    resolveServiceRequest: vi.fn<typeof actual.resolveServiceRequest>(),
  }
})

const req = (id: number, over: Partial<lib.StaffServiceRequest> = {}): lib.StaffServiceRequest => ({
  id,
  session_id: 10,
  table_name: `B0${id}`,
  type: 'call_staff',
  note: null,
  status: 'pending',
  created_at: '2026-12-19 10:05:00',
  handled_by: null,
  handled_by_name: null,
  ...over,
})

const mounted: VueWrapper[] = []
afterEach(() => {
  while (mounted.length) mounted.pop()!.unmount()
})

async function mountView(list: lib.StaffServiceRequest[] | Error, withBranch = true) {
  setActivePinia(createPinia())
  if (list instanceof Error) vi.mocked(lib.fetchServiceRequests).mockRejectedValue(list)
  else vi.mocked(lib.fetchServiceRequests).mockResolvedValue(list)
  if (withBranch) {
    useAuthStore().user = {
      id: 1, name: 'NV', email: null, phone: null, role: 'staff',
      branches: [{ id: 2, code: 'q1', name: 'Q1', station: null }],
    }
  } else {
    useAuthStore().user = null
  }
  const w = mount(ServiceRequestsView)
  mounted.push(w)
  await flushPromises()
  return w
}

describe('ServiceRequestsView (G-03)', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    beepStart.mockClear()
    vi.stubGlobal('AudioContext', FakeAudioContext)
    useAlertSound().disable()
    vi.mocked(lib.acknowledgeServiceRequest).mockResolvedValue({
      id: 1, status: 'acknowledged', handled_by: 1, handled_at: 'x',
    })
    vi.mocked(lib.resolveServiceRequest).mockResolvedValue({
      id: 1, status: 'resolved', handled_by: 1, handled_at: 'x',
    })
  })

  it('chưa chọn chi nhánh → nhắc chọn, không gọi API', async () => {
    const w = await mountView([], false)
    expect(w.find('[data-testid="no-branch"]').exists()).toBe(true)
    expect(lib.fetchServiceRequests).not.toHaveBeenCalled()
  })

  it('hiển thị danh sách kèm loại, ghi chú, trạng thái và người xử lý', async () => {
    const w = await mountView([
      req(1, { type: 'need_item', note: 'Thêm đá' }),
      req(2, { status: 'acknowledged', handled_by: 9, handled_by_name: 'Lan' }),
    ])
    expect(lib.fetchServiceRequests).toHaveBeenCalledWith(2)
    const items = w.findAll('[data-testid="request-item"]')
    expect(items).toHaveLength(2)
    const first = items[0]!
    const second = items[1]!
    expect(first.text()).toContain('B01')
    expect(first.text()).toContain('Xin thêm đá/khăn/chén')
    expect(first.text()).toContain('Thêm đá')
    expect(first.text()).toContain('Chờ xử lý')
    expect(first.find('[data-testid="acknowledge"]').exists()).toBe(true)
    expect(second.text()).toContain('Đã tiếp nhận')
    expect(second.text()).toContain('Đang xử lý: Lan')
    expect(second.find('[data-testid="acknowledge"]').exists()).toBe(false)
    expect(second.find('[data-testid="resolve"]').exists()).toBe(true)
  })

  it('tiếp nhận gọi API và tải lại danh sách', async () => {
    const w = await mountView([req(1)])
    vi.mocked(lib.fetchServiceRequests).mockResolvedValue([req(1, { status: 'acknowledged', handled_by_name: 'NV' })])
    await w.find('[data-testid="acknowledge"]').trigger('click')
    await flushPromises()
    expect(lib.acknowledgeServiceRequest).toHaveBeenCalledWith(2, 1)
    expect(lib.fetchServiceRequests).toHaveBeenCalledTimes(2)
    expect(w.text()).toContain('Đã tiếp nhận')
  })

  it('xử lý xong gọi API và bỏ yêu cầu khỏi danh sách', async () => {
    const w = await mountView([req(1), req(2)])
    vi.mocked(lib.resolveServiceRequest).mockResolvedValue({
      id: 1, status: 'resolved', handled_by: 1, handled_at: 'x',
    })
    vi.mocked(lib.fetchServiceRequests).mockResolvedValue([req(2)])
    await w.find('[data-testid="resolve"]').trigger('click')
    await flushPromises()
    expect(lib.resolveServiceRequest).toHaveBeenCalledWith(2, 1)
    expect(w.findAll('[data-testid="request-item"]')).toHaveLength(1)
    expect(w.text()).not.toContain('B01')
  })

  it('409 → báo lỗi thân thiện và tải lại danh sách', async () => {
    const w = await mountView([req(1)])
    vi.mocked(lib.acknowledgeServiceRequest).mockRejectedValue(
      new ApiError(409, 'x', { code: 'request_not_pending' }),
    )
    vi.mocked(lib.fetchServiceRequests).mockResolvedValue([])
    await w.find('[data-testid="acknowledge"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="problem"]').text()).toContain('đã được tiếp nhận hoặc đã xử lý')
    expect(lib.fetchServiceRequests).toHaveBeenCalledTimes(2)
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('danh sách rỗng', async () => {
    const w = await mountView([])
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('lỗi tải → hiện lỗi và nút thử lại', async () => {
    const w = await mountView(new ApiError(500, 'Lỗi máy chủ'))
    expect(w.find('[role="alert"]').text()).toContain('Lỗi máy chủ')
    vi.mocked(lib.fetchServiceRequests).mockResolvedValue([req(1)])
    await w.find('[role="alert"] button').trigger('click')
    await flushPromises()
    expect(w.findAll('[data-testid="request-item"]')).toHaveLength(1)
  })

  it('RT-11: sự kiện gọi nhân viên → tải lại danh sách', async () => {
    const w = await mountView([])
    vi.mocked(lib.fetchServiceRequests).mockResolvedValue([req(1)])
    emit('branch.2.service', '.service.request.created')
    await flushPromises()
    expect(w.findAll('[data-testid="request-item"]')).toHaveLength(1)
  })

  describe('RT-10: nhắc lượt gọi chờ quá 3 phút', () => {
    beforeEach(() => {
      vi.useFakeTimers()
      vi.setSystemTime(new Date('2026-12-19T10:10:00'))
    })
    afterEach(() => vi.useRealTimers())

    it('pending quá 3 phút → tô đỏ; chưa quá thì không', async () => {
      const w = await mountView([
        req(1, { created_at: '2026-12-19 10:09:00' }), // mới 1 phút → chưa quá
        req(2, { created_at: '2026-12-19 10:00:00' }), // 10 phút → quá hạn
      ])
      const items = w.findAll('[data-testid="request-item"]')
      expect(items[0]!.attributes('data-overdue')).toBe('false')
      expect(items[1]!.attributes('data-overdue')).toBe('true')
    })

    it('đã acknowledged dù tạo lâu vẫn không tô đỏ', async () => {
      const w = await mountView([
        req(1, { created_at: '2026-12-19 10:00:00', status: 'acknowledged', handled_by: 9, handled_by_name: 'Lan' }),
      ])
      expect(w.find('[data-testid="request-item"]').attributes('data-overdue')).toBe('false')
    })

    it('lần tải đầu đã có yêu cầu quá hạn → tô đỏ ngay nhưng không kêu', async () => {
      await mountView([req(1, { created_at: '2026-12-19 10:00:00' })])
      expect(beepStart).not.toHaveBeenCalled()
    })

    it('phát sinh overdue mới ở lần tải sau (đã bật âm thanh) → kêu đúng 1 lần', async () => {
      const w = await mountView([req(1, { created_at: '2026-12-19 10:08:30' })]) // chưa quá 3 phút
      await w.find('[data-testid="sound-toggle"]').trigger('click')
      beepStart.mockClear()
      vi.setSystemTime(new Date('2026-12-19T10:12:00')) // giờ đã quá 3 phút
      vi.advanceTimersByTime(10000) // chu kỳ thăm dò
      await flushPromises()
      expect(w.find('[data-testid="request-item"]').attributes('data-overdue')).toBe('true')
      expect(beepStart).toHaveBeenCalledTimes(1)
    })

    it('tiếp nhận yêu cầu đang tô đỏ → hết tô đỏ', async () => {
      const w = await mountView([req(1, { created_at: '2026-12-19 10:00:00' })])
      expect(w.find('[data-testid="request-item"]').attributes('data-overdue')).toBe('true')
      vi.mocked(lib.fetchServiceRequests).mockResolvedValue([
        req(1, { created_at: '2026-12-19 10:00:00', status: 'acknowledged', handled_by: 9, handled_by_name: 'Lan' }),
      ])
      await w.find('[data-testid="acknowledge"]').trigger('click')
      await flushPromises()
      expect(w.find('[data-testid="request-item"]').attributes('data-overdue')).toBe('false')
    })
  })
})
