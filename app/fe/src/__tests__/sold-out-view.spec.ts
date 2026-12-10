import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import SoldOutView from '@/views/admin/SoldOutView.vue'
import { ApiError } from '@/lib/api'
import * as so from '@/lib/soldOut'
import * as items from '@/lib/menuItems'
import { useAuthStore } from '@/stores/auth'

vi.mock('@/lib/soldOut', async (orig) => {
  const a = await orig<typeof import('@/lib/soldOut')>()
  return { ...a, fetchSoldOut: vi.fn<typeof a.fetchSoldOut>(), setSoldOut: vi.fn<typeof a.setSoldOut>() }
})
vi.mock('@/lib/menuItems', async (orig) => {
  const a = await orig<typeof import('@/lib/menuItems')>()
  return { ...a, fetchMenuItems: vi.fn<typeof a.fetchMenuItems>() }
})

const item = (id: number, name: string) => ({ id, name, category_id: 1, price: 55000, status: 'on_sale' }) as items.MenuItem

function mountView(branch: number | null = 1) {
  setActivePinia(createPinia())
  const auth = useAuthStore()
  Object.defineProperty(auth, 'currentBranch', { value: branch === null ? null : { id: branch } })
  return mount(SoldOutView)
}

beforeEach(() => {
  vi.clearAllMocks()
  vi.mocked(items.fetchMenuItems).mockResolvedValue([item(1, 'Phở bò'), item(2, 'Trà đào')])
  vi.mocked(so.fetchSoldOut).mockResolvedValue([{ branch_id: 1, item_id: 2, sold_out: true }])
})

describe('SoldOutView', () => {
  it('hiển thị đúng trạng thái ban đầu', async () => {
    const w = mountView()
    await flushPromises()
    const sw = w.findAll('[data-testid=toggle]')
    expect(sw[0]!.attributes('aria-checked')).toBe('false')
    expect(sw[1]!.attributes('aria-checked')).toBe('true')
    expect(sw[1]!.text()).toBe('Tạm hết')
  })

  it('bấm công tắc gọi API đúng chi nhánh và cập nhật', async () => {
    vi.mocked(so.setSoldOut).mockResolvedValue({ branch_id: 1, item_id: 1, sold_out: true })
    const w = mountView()
    await flushPromises()
    await w.findAll('[data-testid=toggle]')[0]!.trigger('click')
    await flushPromises()
    expect(so.setSoldOut).toHaveBeenCalledWith(1, 1, true, false)
    expect(w.findAll('[data-testid=toggle]')[0]!.attributes('aria-checked')).toBe('true')
  })

  it('tick tự mở bán lại thì gửi cờ reopen_next_day', async () => {
    vi.mocked(so.setSoldOut).mockResolvedValue({ branch_id: 1, item_id: 1, sold_out: true })
    const w = mountView()
    await flushPromises()
    await w.get('[data-testid=reopen]').setValue(true)
    await w.findAll('[data-testid=toggle]')[0]!.trigger('click')
    await flushPromises()
    expect(so.setSoldOut).toHaveBeenCalledWith(1, 1, true, true)
  })

  it('lỗi API giữ nguyên trạng thái và báo lỗi', async () => {
    vi.mocked(so.setSoldOut).mockRejectedValue(new ApiError(403, 'Không có quyền.', { code: 'forbidden' }))
    const w = mountView()
    await flushPromises()
    await w.findAll('[data-testid=toggle]')[0]!.trigger('click')
    await flushPromises()
    expect(w.findAll('[data-testid=toggle]')[0]!.attributes('aria-checked')).toBe('false')
    expect(w.get('[data-testid=problem]').text()).toBe('Không có quyền.')
  })

  it('tìm theo tên bỏ dấu', async () => {
    const w = mountView()
    await flushPromises()
    await w.get('[data-testid=search]').setValue('pho')
    expect(w.findAll('[data-testid=item-row]')).toHaveLength(1)
  })

  it('chưa chọn chi nhánh thì nhắc và không gọi API', async () => {
    const w = mountView(null)
    await flushPromises()
    expect(w.find('[data-testid=no-branch]').exists()).toBe(true)
    expect(so.fetchSoldOut).not.toHaveBeenCalled()
  })
})
