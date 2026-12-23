import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import MenuItemFormDialog from '@/components/admin/MenuItemFormDialog.vue'
import OwnItemsView from '@/views/admin/OwnItemsView.vue'
import { ApiError, web } from '@/lib/api'
import { useAuthStore } from '@/stores/auth'

vi.mock('@/lib/api', async (orig) => ({
  ...(await orig<typeof import('@/lib/api')>()),
  web: vi.fn<typeof import('@/lib/api').web>(),
}))

const item = (id: number, approval_status: string, reject_reason: string | null = null) => ({
  id,
  category_id: 1,
  name: `Món ${id}`,
  price: 50000,
  compare_price: null,
  description: null,
  image_url: null,
  labels: [],
  station: 'kitchen',
  status: 'on_sale',
  time_from: null,
  time_to: null,
  sort: id,
  approval_status,
  reject_reason,
})

let list: ReturnType<typeof item>[]

beforeEach(() => {
  setActivePinia(createPinia())
  useAuthStore().user = {
    name: 'Q',
    email: 'm@sora.test',
    phone: null,
    role: 'manager',
    branches: [{ id: 7, name: 'Q1' }],
  } as never
  list = [item(1, 'draft'), item(2, 'pending'), item(3, 'approved'), item(4, 'rejected', 'Giá cao')]
  vi.mocked(web).mockReset()
  vi.mocked(web).mockImplementation(
    async (path) => (path === '/menu/categories' ? [{ id: 1, name: 'Đặc sản' }] : list) as never,
  )
})

const open = async () => {
  const w = mount(OwnItemsView)
  await flushPromises()
  return w
}

describe('OwnItemsView', () => {
  it('hiện trạng thái, lý do từ chối; chỉ Nháp/Từ chối có nút', async () => {
    const rows = (await open()).findAll('[data-testid="own-item"]')
    expect(rows.map((r) => r.findAll('button').map((b) => b.text()))).toEqual([
      ['Sửa', 'Gửi duyệt'],
      [],
      [],
      ['Sửa', 'Gửi lại'],
    ])
    expect(rows[1]!.text()).toContain('Chờ duyệt')
    expect(rows[3]!.text()).toContain('Lý do từ chối: Giá cao')
  })

  it('gửi duyệt; 409 thì báo lỗi và tải lại', async () => {
    const w = await open()
    vi.mocked(web).mockRejectedValueOnce(
      new ApiError(409, 'Không gửi được.', { code: 'item_not_editable' }),
    )
    await w.findAll('[data-testid="own-item"] button')[1]!.trigger('click')
    await flushPromises()
    expect(web).toHaveBeenCalledWith('/branches/7/own-items/1/submit', { method: 'POST' })
    expect(w.text()).toContain('Món 1: Không gửi được.')
    expect(vi.mocked(web).mock.calls.filter((c) => c[0] === '/branches/7/own-items')).toHaveLength(
      2,
    )
  })

  it('form món riêng: không có chọn chi nhánh, lưu bằng PUT own-items', async () => {
    const w = await open()
    await w.findAll('[data-testid="own-item"] button')[0]!.trigger('click')
    const form = w.findComponent(MenuItemFormDialog)
    expect(form.find('[data-testid="branch-scope"]').exists()).toBe(false)
    await form.find('form').trigger('submit')
    await flushPromises()
    expect(web).toHaveBeenCalledWith(
      '/branches/7/own-items/1',
      expect.objectContaining({ method: 'PUT' }),
    )
  })

  it('tạo mới gửi POST', async () => {
    const w = await open()
    await w.find('[data-testid="add"]').trigger('click')
    const form = w.findComponent(MenuItemFormDialog)
    await form.find('input[name="name"]').setValue('Gỏi cá')
    await form.find('select[name="category_id"]').setValue(1)
    await form.find('input[name="price"]').setValue('60000')
    await form.find('form').trigger('submit')
    await flushPromises()
    expect(web).toHaveBeenCalledWith(
      '/branches/7/own-items',
      expect.objectContaining({ method: 'POST' }),
    )
  })
})
