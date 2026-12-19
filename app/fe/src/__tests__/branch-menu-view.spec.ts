import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import BranchMenuView from '@/views/admin/BranchMenuView.vue'
import { ApiError } from '@/lib/api'
import * as bm from '@/lib/branchMenu'
import * as cats from '@/lib/categories'
import * as items from '@/lib/menuItems'
import { useAuthStore } from '@/stores/auth'

vi.mock('@/lib/branchMenu', async (orig) => {
  const a = await orig<typeof import('@/lib/branchMenu')>()
  return { ...a, fetchItemOverrides: vi.fn<typeof a.fetchItemOverrides>(), setItemEnabled: vi.fn<typeof a.setItemEnabled>(),
    fetchItemPrices: vi.fn<typeof a.fetchItemPrices>(),
    setItemPrice: vi.fn<typeof a.setItemPrice>(),
    resetItemPrice: vi.fn<typeof a.resetItemPrice>(),
    fetchItemHours: vi.fn<typeof a.fetchItemHours>(),
    setItemHours: vi.fn<typeof a.setItemHours>(),
    resetItemHours: vi.fn<typeof a.resetItemHours>(),
  }
})
vi.mock('@/lib/categories', async (orig) => {
  const a = await orig<typeof import('@/lib/categories')>()
  return { ...a, fetchCategories: vi.fn<typeof a.fetchCategories>() }
})
vi.mock('@/lib/menuItems', async (orig) => {
  const a = await orig<typeof import('@/lib/menuItems')>()
  return { ...a, fetchMenuItems: vi.fn<typeof a.fetchMenuItems>() }
})

const item = (id: number, name: string, category_id = 1) =>
  ({ id, name, category_id, price: 55000, status: 'on_sale' }) as items.MenuItem

function mountView(branch: number | null = 1) {
  setActivePinia(createPinia())
  const auth = useAuthStore()
  Object.defineProperty(auth, 'currentBranch', { value: branch === null ? null : { id: branch } })
  return mount(BranchMenuView)
}

beforeEach(() => {
  vi.clearAllMocks()
  vi.mocked(cats.fetchCategories).mockResolvedValue([
    { id: 1, name: 'Món chính' },
    { id: 2, name: 'Đồ uống' },
  ] as cats.Category[])
  vi.mocked(items.fetchMenuItems).mockResolvedValue([item(1, 'Phở bò'), item(2, 'Trà đào', 2)])
  vi.mocked(bm.fetchItemOverrides).mockResolvedValue([{ branch_id: 1, item_id: 2, enabled: false }])
  vi.mocked(bm.fetchItemPrices).mockResolvedValue([{ branch_id: 1, item_id: 1, price: 60000, base_price: 55000 }])
  vi.mocked(bm.fetchItemHours).mockResolvedValue([
    {
      branch_id: 1,
      item_id: 1,
      time_from: '06:00',
      time_to: '10:00',
      base_time_from: null,
      base_time_to: null,
    },
  ])
})

describe('BranchMenuView', () => {
  it('món chưa ghi đè mặc định đang bán, món đã tắt hiển thị tắt', async () => {
    const w = mountView()
    await flushPromises()
    const sw = w.findAll('[data-testid=toggle]')
    expect(sw[0]!.attributes('aria-checked')).toBe('true')
    expect(sw[1]!.attributes('aria-checked')).toBe('false')
  })

  it('bật/tắt gọi API đúng chi nhánh và cập nhật', async () => {
    vi.mocked(bm.setItemEnabled).mockResolvedValue({ branch_id: 1, item_id: 1, enabled: false })
    const w = mountView()
    await flushPromises()
    await w.findAll('[data-testid=toggle]')[0]!.trigger('click')
    await flushPromises()
    expect(bm.setItemEnabled).toHaveBeenCalledWith(1, 1, false)
    expect(w.findAll('[data-testid=toggle]')[0]!.attributes('aria-checked')).toBe('false')
  })

  it('lỗi API giữ nguyên trạng thái và báo lỗi', async () => {
    vi.mocked(bm.setItemEnabled).mockRejectedValue(new ApiError(403, 'Không có quyền.', { code: 'forbidden' }))
    const w = mountView()
    await flushPromises()
    await w.findAll('[data-testid=toggle]')[0]!.trigger('click')
    await flushPromises()
    expect(w.findAll('[data-testid=toggle]')[0]!.attributes('aria-checked')).toBe('true')
    expect(w.text()).toContain('Không có quyền.')
  })

  it('lọc theo danh mục phía client', async () => {
    const w = mountView()
    await flushPromises()
    await w.find('[data-testid=filter-category]').setValue(2)
    expect(w.findAll('[data-testid=item-row]')).toHaveLength(1)
  })

  it('chưa chọn chi nhánh thì không gọi API', async () => {
    const w = mountView(null)
    await flushPromises()
    expect(w.find('[data-testid=no-branch]').exists()).toBe(true)
    expect(bm.fetchItemOverrides).not.toHaveBeenCalled()
  })

  it('đánh dấu món giá riêng, đặt giá và trở về giá chung', async () => {
    vi.mocked(bm.setItemPrice).mockResolvedValue({ branch_id: 1, item_id: 2, price: 30000, base_price: 55000 })
    vi.mocked(bm.resetItemPrice).mockResolvedValue({ branch_id: 1, item_id: 1, price: null, base_price: 55000 })
    const w = mountView()
    await flushPromises()
    expect(w.findAll('[data-testid=own-price]')).toHaveLength(1)
    expect(w.findAll('[data-testid=item-row]')[0]!.text()).toContain('60.000')

    await w.findAll('[data-testid=price-edit]')[1]!.trigger('click')
    await w.find('[data-testid=price-input]').setValue('abc')
    await w.find('form').trigger('submit')
    expect(w.find('[data-testid=price-error]').exists()).toBe(true)
    await w.find('[data-testid=price-input]').setValue('30000')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(bm.setItemPrice).toHaveBeenCalledWith(1, 2, 30000)
    expect(w.findAll('[data-testid=own-price]')).toHaveLength(2)

    await w.findAll('[data-testid=price-reset]')[0]!.trigger('click')
    await flushPromises()
    expect(bm.resetItemPrice).toHaveBeenCalledWith(1, 1)
    expect(w.findAll('[data-testid=own-price]')).toHaveLength(1)
  })

  it('hiện khung giờ hiệu lực, đặt khung giờ riêng và trở về khung giờ chung', async () => {
    vi.mocked(bm.setItemHours).mockResolvedValue({
      branch_id: 1,
      item_id: 2,
      time_from: '18:00',
      time_to: '02:00',
      base_time_from: null,
      base_time_to: null,
    })
    vi.mocked(bm.resetItemHours).mockResolvedValue({
      branch_id: 1,
      item_id: 1,
      time_from: null,
      time_to: null,
      base_time_from: null,
      base_time_to: null,
    })
    const w = mountView()
    await flushPromises()
    expect(w.findAll('[data-testid=own-hours]')).toHaveLength(1)
    expect(w.findAll('[data-testid=effective-hours]')[0]!.text()).toContain('6:00–10:00')
    expect(w.findAll('[data-testid=effective-hours]')[1]!.text()).toContain('Cả ngày')

    await w.findAll('[data-testid=hours-edit]')[1]!.trigger('click')
    await w.find('[data-testid=hours-from]').setValue('18:00')
    await w.find('[data-testid=hours-to]').setValue('18:00')
    await w.find('form').trigger('submit')
    expect(w.find('[data-testid=hours-error]').exists()).toBe(true)
    await w.find('[data-testid=hours-to]').setValue('02:00')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(bm.setItemHours).toHaveBeenCalledWith(1, 2, '18:00', '02:00')
    expect(w.findAll('[data-testid=own-hours]')).toHaveLength(2)

    await w.findAll('[data-testid=hours-reset]')[0]!.trigger('click')
    await flushPromises()
    expect(bm.resetItemHours).toHaveBeenCalledWith(1, 1)
    expect(w.findAll('[data-testid=own-hours]')).toHaveLength(1)
  })
})
