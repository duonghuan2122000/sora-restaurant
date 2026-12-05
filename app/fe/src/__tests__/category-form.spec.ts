import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import CategoryFormDialog from '@/components/admin/CategoryFormDialog.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/categories'

vi.mock('@/lib/categories', async (orig) => {
  const actual = await orig<typeof import('@/lib/categories')>()
  return {
    ...actual,
    createCategory: vi.fn<typeof actual.createCategory>(),
    updateCategory: vi.fn<typeof actual.updateCategory>(),
  }
})
const createMock = vi.mocked(lib.createCategory)
const updateMock = vi.mocked(lib.updateCategory)

const existing: lib.Category = {
  id: 5,
  name: 'Bữa sáng',
  sort: 1,
  visible: false,
  time_from: '06:00',
  time_to: '10:00',
}

describe('CategoryFormDialog', () => {
  beforeEach(() => {
    createMock.mockReset()
    updateMock.mockReset()
  })

  it('tên rỗng → lỗi dưới ô, không gọi máy chủ', async () => {
    const w = mount(CategoryFormDialog)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('Vui lòng nhập tên danh mục.')
    expect(createMock).not.toHaveBeenCalled()
  })

  it('thiếu một đầu khung giờ → lỗi ở ô giờ', async () => {
    const w = mount(CategoryFormDialog)
    await w.find('input[name=name]').setValue('Tráng miệng')
    await w.find('input[name=time_from]').setValue('06:00')
    await w.find('form').trigger('submit')
    expect(w.text()).toContain('Nhập cả giờ kết thúc')
    expect(createMock).not.toHaveBeenCalled()
  })

  it('tạo mới: gửi payload, ô giờ trống là null, phát saved', async () => {
    createMock.mockResolvedValue({ ...existing, id: 9 })
    const w = mount(CategoryFormDialog)
    await w.find('input[name=name]').setValue('Đồ uống')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(createMock).toHaveBeenCalledTimes(1)
    expect(createMock.mock.calls[0]![0]).toMatchObject({ name: 'Đồ uống', time_from: '', visible: true })
    expect(w.emitted('saved')).toHaveLength(1)
  })

  it('422 hiện dưới đúng ô và giữ dữ liệu', async () => {
    createMock.mockRejectedValue(
      new ApiError(422, 'Dữ liệu không hợp lệ.', {
        code: 'validation_failed',
        errors: { name: ['Tên danh mục đã tồn tại.'] },
      }),
    )
    const w = mount(CategoryFormDialog)
    await w.find('input[name=name]').setValue('Đồ uống')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('Tên danh mục đã tồn tại.')
    expect((w.find('input[name=name]').element as HTMLInputElement).value).toBe('Đồ uống')
    expect(w.emitted('saved')).toBeUndefined()
  })

  it('chống bấm đôi', async () => {
    let resolve!: (c: lib.Category) => void
    createMock.mockReturnValue(new Promise((r) => (resolve = r)))
    const w = mount(CategoryFormDialog)
    await w.find('input[name=name]').setValue('A')
    await w.find('form').trigger('submit')
    await w.find('form').trigger('submit')
    expect(createMock).toHaveBeenCalledTimes(1)
    resolve(existing)
    await flushPromises()
  })

  it('sửa: nạp sẵn dữ liệu và gọi updateCategory', async () => {
    updateMock.mockResolvedValue(existing)
    const w = mount(CategoryFormDialog, { props: { category: existing } })
    expect((w.find('input[name=name]').element as HTMLInputElement).value).toBe('Bữa sáng')
    expect((w.find('input[name=time_from]').element as HTMLInputElement).value).toBe('06:00')
    expect((w.find('input[name=visible]').element as HTMLInputElement).checked).toBe(false)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(updateMock.mock.calls[0]![0]).toBe(5)
  })
})
