import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import CategoryListView from '@/views/admin/CategoryListView.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/categories'

vi.mock('@/lib/categories', async (orig) => {
  const actual = await orig<typeof import('@/lib/categories')>()
  return {
    ...actual,
    fetchCategories: vi.fn<typeof actual.fetchCategories>(),
    setCategoryVisible: vi.fn<typeof actual.setCategoryVisible>(),
    deleteCategory: vi.fn<typeof actual.deleteCategory>(),
  }
})
const fetchMock = vi.mocked(lib.fetchCategories)
const visibleMock = vi.mocked(lib.setCategoryVisible)
const deleteMock = vi.mocked(lib.deleteCategory)

const mk = (id: number, name: string, extra: Partial<lib.Category> = {}): lib.Category => ({
  id,
  name,
  sort: id,
  visible: true,
  time_from: null,
  time_to: null,
  ...extra,
})

const btn = (w: ReturnType<typeof mount>, text: string) =>
  w.findAll('button').find((b) => b.text() === text)!

async function mountView() {
  const w = mount(CategoryListView)
  await flushPromises()
  return w
}

describe('CategoryListView', () => {
  beforeEach(() => {
    fetchMock.mockReset()
    visibleMock.mockReset()
    deleteMock.mockReset()
    fetchMock.mockResolvedValue([
      mk(1, 'Bữa sáng', { time_from: '06:00', time_to: '10:00' }),
      mk(2, 'Đồ uống', { visible: false }),
    ])
  })

  it('hiện danh sách, khung giờ và nhãn ẩn', async () => {
    const w = await mountView()
    const rows = w.findAll('[data-testid=category-row]')
    expect(rows).toHaveLength(2)
    expect(rows[0]!.text()).toContain('06:00–10:00')
    expect(rows[1]!.text()).toContain('Đang ẩn')
    expect(rows[1]!.text()).toContain('Cả ngày')
  })

  it('rỗng và lỗi tải + thử lại', async () => {
    fetchMock.mockResolvedValueOnce([])
    const empty = await mountView()
    expect(empty.find('[data-testid=empty]').exists()).toBe(true)
    fetchMock.mockRejectedValueOnce(new ApiError(500, 'Máy chủ lỗi.', { code: 'server_error' }))
    const w = await mountView()
    expect(w.find('[role=alert]').text()).toContain('Máy chủ lỗi.')
    await btn(w, 'Thử lại').trigger('click')
    await flushPromises()
    expect(w.findAll('[data-testid=category-row]')).toHaveLength(2)
  })

  it('ẩn nhanh cập nhật dòng; lỗi giữ nguyên và báo', async () => {
    visibleMock.mockResolvedValueOnce(mk(1, 'Bữa sáng', { visible: false }))
    const w = await mountView()
    await btn(w, 'Ẩn').trigger('click')
    await flushPromises()
    expect(w.findAll('[data-testid=category-row]')[0]!.text()).toContain('Đang ẩn')
    visibleMock.mockRejectedValueOnce(new ApiError(403, 'Không có quyền.', { code: 'forbidden' }))
    await btn(w, 'Hiện').trigger('click')
    await flushPromises()
    expect(w.text()).toContain('Không có quyền.')
    expect(w.findAll('[data-testid=category-row]')[0]!.text()).toContain('Đang ẩn')
  })

  it('Thêm mở form; lưu xong đóng và tải lại', async () => {
    const w = await mountView()
    await btn(w, 'Thêm danh mục').trigger('click')
    expect(w.find('[role=dialog]').exists()).toBe(true)
    w.findComponent({ name: 'CategoryFormDialog' }).vm.$emit('saved', mk(3, 'Mới'))
    await flushPromises()
    expect(w.find('[role=dialog]').exists()).toBe(false)
    expect(w.text()).toContain('Đã thêm danh mục.')
    expect(fetchMock).toHaveBeenCalledTimes(2)
  })

  it('xóa có xác nhận và bỏ dòng', async () => {
    deleteMock.mockResolvedValue(undefined)
    const w = await mountView()
    await w.findAll('button').filter((b) => b.text() === 'Xóa')[0]!.trigger('click')
    expect(w.find('[role=alertdialog]').exists()).toBe(true)
    await w.find('[role=alertdialog]').findAll('button').find((b) => b.text() === 'Xóa')!.trigger('click')
    await flushPromises()
    expect(deleteMock).toHaveBeenCalledWith(1)
    expect(w.findAll('[data-testid=category-row]')).toHaveLength(1)
    expect(w.find('[role=alertdialog]').exists()).toBe(false)
  })

  it('xóa danh mục còn món → thông báo riêng, giữ dòng', async () => {
    deleteMock.mockRejectedValue(
      new ApiError(409, 'Xung đột.', { code: 'category_not_empty' }),
    )
    const w = await mountView()
    await w.findAll('button').filter((b) => b.text() === 'Xóa')[0]!.trigger('click')
    await w.find('[role=alertdialog]').findAll('button').find((b) => b.text() === 'Xóa')!.trigger('click')
    await flushPromises()
    expect(w.text()).toContain('Danh mục còn món')
    expect(w.findAll('[data-testid=category-row]')).toHaveLength(2)
  })
})
