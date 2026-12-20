import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { ApiError } from '@/lib/api'
import { fetchBranchMenu, type BranchMenu } from '@/lib/customerMenu'
import { hourMap, validateItemHours } from '@/lib/branchMenu'
// RT-08: màn này nghe kênh menu; test không mở kết nối thật.
vi.mock('@/lib/echo', () => ({
  createEcho: () => ({
    channel: () => ({ listen: () => {} }),
    leaveChannel: () => {},
    disconnect: () => {},
    connector: { pusher: { connection: { state: 'connected', bind: () => {} } } },
  }),
}))

import BranchMenuView from '@/views/customer/BranchMenuView.vue'

const apiMock = vi.hoisted(() => vi.fn<(...a: unknown[]) => Promise<unknown>>())
vi.mock('@/lib/api', async (orig) => ({
  ...(await orig<typeof import('@/lib/api')>()),
  api: apiMock,
}))

const data: BranchMenu = {
  branch: { id: 1, code: 'sora-q1', name: 'Sora Quận 1' },
  categories: [
    {
      id: 1,
      name: 'Khai vị',
      items: [
        {
          id: 101,
          category_id: 1,
          name: 'Gỏi cuốn tôm thịt',
          price: 45000,
          compare_price: null,
          station: 'quay',
          sold_out: false,
        },
      ],
    },
    {
      id: 2,
      name: 'Món chính',
      items: [
        {
          id: 201,
          category_id: 2,
          name: 'Bún bò Huế',
          price: 59000,
          compare_price: null,
          station: 'bep',
          sold_out: true,
        },
      ],
    },
  ],
}

async function mountAt(code = 'sora-q1') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/m/b/:branchCode', name: 'customer-branch-menu', component: BranchMenuView }],
  })
  await router.push(`/m/b/${code}`)
  await router.isReady()
  const w = mount(BranchMenuView, { global: { plugins: [router] } })
  await flushPromises()
  return { w, router }
}

describe('QR chung chi nhánh — menu chỉ xem (D-09)', () => {
  beforeEach(() => {
    apiMock.mockReset().mockResolvedValue(data)
  })

  it('fetchBranchMenu gọi đúng URL và mã hóa mã chi nhánh', async () => {
    await fetchBranchMenu('a b')
    expect(apiMock).toHaveBeenCalledWith('/customer/branches/a%20b/menu')
  })

  it('hiện tên chi nhánh + món của chi nhánh, không có nút gọi món/giỏ/gọi nhân viên', async () => {
    const { w } = await mountAt()
    expect(apiMock).toHaveBeenCalledWith('/customer/branches/sora-q1/menu')
    expect(w.find('.sora-menu-header__branch').text()).toBe('Sora Quận 1')
    expect(w.find('.sora-menu-header__table').exists()).toBe(false)
    expect(w.text()).toContain('Gỏi cuốn tôm thịt')
    expect(w.text()).toContain('Bún bò Huế')
    expect(w.text()).toContain('Tạm hết')
    expect(w.text()).toContain('Chỉ xem thực đơn')

    const labels = w.findAll('button').map((b) => b.text())
    expect(labels.some((t) => /Thêm vào giỏ|Gọi nhân viên|Xem giỏ|Gửi đơn/.test(t))).toBe(false)
    expect(w.find('.sora-item-sheet').exists()).toBe(false)

    await w.find('.sora-menu-card').trigger('click')
    expect(w.find('.sora-item-sheet').exists()).toBe(false)
  })

  it('tìm món bỏ dấu ở chế độ chỉ xem', async () => {
    const { w } = await mountAt()
    await w.find('input[type=search]').setValue('bun bo')
    expect(w.text()).toContain('Bún bò Huế')
    expect(w.text()).not.toContain('Gỏi cuốn tôm thịt')
  })

  it('chi nhánh tạm nghỉ: hiện trang "Quán đang tạm nghỉ" và thử lại được', async () => {
    apiMock.mockRejectedValue(new ApiError(409, 'x', { code: 'branch_unavailable' }))
    const { w } = await mountAt()
    expect(w.find('h1').text()).toBe('Quán đang tạm nghỉ')
    expect(w.find('[role=alert]').text()).toContain('tạm nghỉ')

    apiMock.mockResolvedValue(data)
    await w.find('button').trigger('click')
    await flushPromises()
    expect(w.find('.sora-menu-header__branch').text()).toBe('Sora Quận 1')
  })

  it('mã chi nhánh không tồn tại: thông báo mã QR không còn hiệu lực', async () => {
    apiMock.mockRejectedValue(new ApiError(404, 'x', { code: 'invalid_branch_code' }))
    const { w } = await mountAt('khong-ton-tai')
    expect(w.find('[role=alert]').text()).toContain('Mã QR không còn hiệu lực')
  })

  it('mất mạng: hiện thông báo của API và nút Thử lại', async () => {
    apiMock.mockRejectedValue(
      new ApiError(0, 'Không kết nối được tới máy chủ, vui lòng kiểm tra mạng và thử lại.', {
        code: 'network_error',
      }),
    )
    const { w } = await mountAt()
    expect(w.find('[role=alert]').text()).toContain('Không kết nối được')
    expect(w.find('button').text()).toBe('Thử lại')
  })
})

describe('khung giờ bán riêng theo chi nhánh (E-09)', () => {
  it('kiểm khung giờ trùng luật món chung', () => {
    expect(validateItemHours('06:00', '10:00')).toBeNull()
    expect(validateItemHours('18:00', '02:00')).toBeNull()
    expect(validateItemHours('06:00', '06:00')).toContain('khác')
    expect(validateItemHours('25:00', '10:00')).toContain('HH:MM')
    expect(validateItemHours('', '10:00')).toContain('HH:MM')
  })

  it('hourMap chỉ lấy món có đủ hai đầu giờ', () => {
    const map = hourMap([
      { branch_id: 1, item_id: 1, time_from: '06:00', time_to: '10:00', base_time_from: null, base_time_to: null },
      { branch_id: 1, item_id: 2, time_from: null, time_to: null, base_time_from: null, base_time_to: null },
    ])
    expect(map).toEqual({ 1: { from: '06:00', to: '10:00' } })
  })
})
