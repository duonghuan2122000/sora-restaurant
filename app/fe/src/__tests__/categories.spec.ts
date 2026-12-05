import { beforeEach, describe, expect, it, vi } from 'vitest'
import * as api from '@/lib/api'
import {
  buildCategoryPayload,
  createCategory,
  deleteCategory,
  emptyCategoryInput,
  fetchCategories,
  formatTimeRange,
  setCategoryVisible,
  updateCategory,
  validateCategory,
} from '@/lib/categories'

vi.mock('@/lib/api', async (orig) => ({
  ...(await orig<typeof import('@/lib/api')>()),
  web: vi.fn<typeof api.web>(),
}))
const webMock = vi.mocked(api.web)

const input = (o: Partial<ReturnType<typeof emptyCategoryInput>> = {}) => ({
  ...emptyCategoryInput(),
  name: 'Bữa sáng',
  ...o,
})

describe('validateCategory', () => {
  it('hợp lệ khi chỉ có tên', () => {
    expect(validateCategory(input())).toEqual({})
  })
  it('tên rỗng hoặc quá 60 ký tự', () => {
    expect(validateCategory(input({ name: '  ' })).name).toBeTruthy()
    expect(validateCategory(input({ name: 'a'.repeat(61) })).name).toBeTruthy()
    expect(validateCategory(input({ name: 'a'.repeat(60) }))).toEqual({})
  })
  it('khung giờ phải đủ cặp và đúng dạng', () => {
    expect(validateCategory(input({ time_from: '06:00' })).time_to).toBeTruthy()
    expect(validateCategory(input({ time_to: '10:00' })).time_from).toBeTruthy()
    expect(validateCategory(input({ time_from: '25:00', time_to: '10:00' })).time_from).toBeTruthy()
    expect(validateCategory(input({ time_from: '22:00', time_to: '02:00' }))).toEqual({})
  })
})

describe('buildCategoryPayload / formatTimeRange', () => {
  it('ô giờ trống gửi null', () => {
    expect(buildCategoryPayload(input({ name: ' A ' }))).toEqual({
      name: 'A',
      visible: true,
      time_from: null,
      time_to: null,
    })
  })
  it('hiển thị khung giờ', () => {
    expect(formatTimeRange({ time_from: null, time_to: null })).toBeNull()
    expect(formatTimeRange({ time_from: '06:00', time_to: '10:00' })).toBe('06:00–10:00')
    expect(formatTimeRange({ time_from: '22:00:00', time_to: '02:00:00' })).toBe(
      '22:00–02:00 (qua nửa đêm)',
    )
  })
})

describe('API', () => {
  beforeEach(() => webMock.mockReset())
  it('fetch nhận mảng hoặc {data}', async () => {
    webMock.mockResolvedValueOnce([{ id: 1 }])
    expect(await fetchCategories()).toHaveLength(1)
    webMock.mockResolvedValueOnce({ data: [{ id: 2 }] })
    expect(await fetchCategories()).toHaveLength(1)
    expect(webMock).toHaveBeenCalledWith('/menu/categories')
  })
  it('create/update/visible/delete gọi đúng đường dẫn', async () => {
    webMock.mockResolvedValue({})
    await createCategory(input())
    expect(webMock.mock.calls[0]![0]).toBe('/menu/categories')
    expect(webMock.mock.calls[0]![1]).toMatchObject({ method: 'POST' })
    await updateCategory(3, input())
    expect(webMock.mock.calls[1]![0]).toBe('/menu/categories/3')
    expect(webMock.mock.calls[1]![1]).toMatchObject({ method: 'PUT' })
    await setCategoryVisible(3, false)
    expect(webMock.mock.calls[2]![1]).toMatchObject({ body: '{"visible":false}' })
    await deleteCategory(3)
    expect(webMock.mock.calls[3]![1]).toMatchObject({ method: 'DELETE' })
  })
})
