import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import MenuItemListView from '@/views/admin/MenuItemListView.vue'
import { ApiError } from '@/lib/api'
import * as categoriesLib from '@/lib/categories'
import * as lib from '@/lib/menuItems'

vi.mock('@/lib/categories', async (orig) => {
  const actual = await orig<typeof import('@/lib/categories')>()
  return { ...actual, fetchCategories: vi.fn<typeof actual.fetchCategories>() }
})
vi.mock('@/lib/menuItems', async (orig) => {
  const actual = await orig<typeof import('@/lib/menuItems')>()
  return {
    ...actual,
    fetchMenuItems: vi.fn<typeof actual.fetchMenuItems>(),
    duplicateMenuItem: vi.fn<typeof actual.duplicateMenuItem>(),
  }
})

const catsMock = vi.mocked(categoriesLib.fetchCategories)
const itemsMock = vi.mocked(lib.fetchMenuItems)
const duplicateMock = vi.mocked(lib.duplicateMenuItem)

const cat = (id: number, name: string): categoriesLib.Category => ({
  id,
  name,
  sort: id,
  visible: true,
  time_from: null,
  time_to: null,
})

const item = (id: number, name: string, extra: Partial<lib.MenuItem> = {}): lib.MenuItem => ({
  id,
  category_id: 1,
  name,
  price: 55000,
  compare_price: null,
  description: null,
  image_url: null,
  labels: [],
  station: 'kitchen',
  status: 'on_sale',
  time_from: null,
  time_to: null,
  sort: id,
  ...extra,
})

const mountView = () => mount(MenuItemListView)

beforeEach(() => {
  vi.clearAllMocks()
  catsMock.mockResolvedValue([cat(1, 'Món chính'), cat(2, 'Đồ uống')])
  itemsMock.mockResolvedValue([item(1, 'Phở bò'), item(2, 'Trà đào', { category_id: 2, status: 'sold_out' })])
})

describe('MenuItemListView', () => {
  it('hiển thị món với tên, danh mục, giá VNĐ, trạm và trạng thái', async () => {
    const w = mountView()
    await flushPromises()
    const rows = w.findAll('[data-testid="item-row"]')
    expect(rows).toHaveLength(2)
    expect(rows[0]!.text()).toContain('Phở bò')
    expect(rows[0]!.text()).toContain('Món chính · Bếp')
    expect(rows[0]!.text()).toContain('55.000 đ')
    expect(rows[0]!.text()).toContain('Đang bán')
    expect(rows[1]!.text()).toContain('Tạm hết')
    expect(itemsMock).toHaveBeenLastCalledWith({ category_id: null, status: null, q: '' })
  })

  it('hiện giá gốc gạch ngang khi có', async () => {
    itemsMock.mockResolvedValue([item(1, 'Phở', { price: 55000, compare_price: 70000 })])
    const w = mountView()
    await flushPromises()
    expect(w.find('s').text()).toBe('70.000 đ')
  })

  it('lọc theo danh mục gọi lại API với category_id', async () => {
    const w = mountView()
    await flushPromises()
    await w.find('[data-testid="filter-category"]').setValue('2')
    await flushPromises()
    expect(itemsMock).toHaveBeenLastCalledWith({ category_id: 2, status: null, q: '' })
  })

  it('lọc theo trạng thái và tìm theo tên kết hợp với nhau', async () => {
    const w = mountView()
    await flushPromises()
    await w.find('[data-testid="filter-status"]').setValue('sold_out')
    await flushPromises()
    await w.find('[data-testid="filter-search"]').setValue('  phở ')
    await flushPromises()
    expect(itemsMock).toHaveBeenLastCalledWith({ category_id: null, status: 'sold_out', q: '  phở ' })
  })

  it('không khớp bộ lọc: thông báo riêng và nút xóa bộ lọc', async () => {
    const w = mountView()
    await flushPromises()
    itemsMock.mockResolvedValueOnce([])
    await w.find('[data-testid="filter-search"]').setValue('zzz')
    await flushPromises()
    expect(w.find('[data-testid="empty"]').text()).toContain('Không có món nào khớp bộ lọc.')
    itemsMock.mockResolvedValueOnce([item(1, 'Phở bò')])
    await w.find('[data-testid="empty"] button').trigger('click')
    await flushPromises()
    expect(itemsMock).toHaveBeenLastCalledWith({ category_id: null, status: null, q: '' })
  })

  it('menu trống (không lọc): hiện "Chưa có món nào"', async () => {
    itemsMock.mockResolvedValue([])
    const w = mountView()
    await flushPromises()
    expect(w.find('[data-testid="empty"]').text()).toBe('Chưa có món nào.')
  })

  it('lỗi tải: hiện thông báo, giữ bộ lọc, thử lại được', async () => {
    const w = mountView()
    await flushPromises()
    itemsMock.mockRejectedValueOnce(new ApiError(500, 'Máy chủ đang bận.', { code: 'server_error' }))
    await w.find('[data-testid="filter-search"]').setValue('phở')
    await flushPromises()
    expect(w.find('[role="alert"]').text()).toContain('Máy chủ đang bận.')
    expect((w.find('[data-testid="filter-search"]').element as HTMLInputElement).value).toBe('phở')
    itemsMock.mockResolvedValueOnce([item(1, 'Phở bò')])
    await w.find('[role="alert"] button').trigger('click')
    await flushPromises()
    expect(w.findAll('[data-testid="item-row"]')).toHaveLength(1)
  })

  it('chỉ áp dụng kết quả của yêu cầu mới nhất', async () => {
    const w = mountView()
    await flushPromises()
    let resolveOld!: (v: lib.MenuItem[]) => void
    itemsMock.mockImplementationOnce(() => new Promise((r) => (resolveOld = r)))
    itemsMock.mockResolvedValueOnce([item(9, 'Bún chả')])
    await w.find('[data-testid="filter-search"]').setValue('a')
    await flushPromises()
    await w.find('[data-testid="filter-search"]').setValue('bún')
    await flushPromises()
    resolveOld([item(8, 'Kết quả cũ')])
    await flushPromises()
    expect(w.text()).toContain('Bún chả')
    expect(w.text()).not.toContain('Kết quả cũ')
  })

  it('nhân bản món: gọi đúng API, tải lại danh sách và báo thành công', async () => {
    const w = mountView()
    await flushPromises()
    duplicateMock.mockResolvedValue(item(3, 'Phở bò (bản sao)'))
    itemsMock.mockResolvedValueOnce([item(1, 'Phở bò'), item(2, 'Trà đào'), item(3, 'Phở bò (bản sao)')])
    await w.findAll('[data-testid="duplicate-item"]')[0]!.trigger('click')
    await flushPromises()
    expect(duplicateMock).toHaveBeenCalledWith(1)
    expect(w.find('[role="status"]').text()).toContain('Đã nhân bản món.')
    expect(w.findAll('[data-testid="item-row"]')).toHaveLength(3)
  })

  it('nhân bản món lỗi: hiện thông báo lỗi, không tải lại thành công', async () => {
    const w = mountView()
    await flushPromises()
    duplicateMock.mockRejectedValueOnce(new ApiError(422, 'Tên món tối đa 80 ký tự.', { code: 'validation_error' }))
    await w.findAll('[data-testid="duplicate-item"]')[0]!.trigger('click')
    await flushPromises()
    expect(w.find('[role="alert"]').text()).toContain('Tên món tối đa 80 ký tự.')
  })
})
