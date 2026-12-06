import { beforeEach, describe, expect, it, vi } from 'vitest'
import * as api from '@/lib/api'
import {
  buildAreaPayload,
  createArea,
  deleteArea,
  emptyAreaInput,
  fetchAreas,
  reorderAreas,
  updateArea,
  validateArea,
} from '@/lib/areas'

vi.mock('@/lib/api', async (orig) => {
  const actual = await orig<typeof import('@/lib/api')>()
  return { ...actual, web: vi.fn<typeof actual.web>() }
})
const webMock = vi.mocked(api.web)

describe('validateArea', () => {
  it('hợp lệ → không lỗi', () => {
    expect(validateArea({ name: 'Tầng 1' })).toEqual({})
  })
  it('rỗng → lỗi tên', () => {
    expect(validateArea(emptyAreaInput()).name).toBeDefined()
  })
  it('chỉ khoảng trắng → lỗi tên', () => {
    expect(validateArea({ name: '   ' }).name).toBeDefined()
  })
  it('quá 60 ký tự → lỗi tên', () => {
    expect(validateArea({ name: 'a'.repeat(61) }).name).toBeDefined()
  })
  it('đúng 60 ký tự → hợp lệ', () => {
    expect(validateArea({ name: 'a'.repeat(60) })).toEqual({})
  })
})

describe('buildAreaPayload', () => {
  it('cắt khoảng trắng đầu/cuối', () => {
    expect(buildAreaPayload({ name: '  Tầng 1  ' })).toEqual({ name: 'Tầng 1' })
  })
})

describe('gọi API', () => {
  beforeEach(() => webMock.mockReset())

  it('fetchAreas: nhận mảng trực tiếp', async () => {
    webMock.mockResolvedValue([{ id: 1, name: 'Tầng 1', sort: 1 }])
    const res = await fetchAreas(2)
    expect(webMock).toHaveBeenCalledWith('/branches/2/areas')
    expect(res).toEqual([{ id: 1, name: 'Tầng 1', sort: 1 }])
  })

  it('fetchAreas: nhận bọc trong { data }', async () => {
    webMock.mockResolvedValue({ data: [{ id: 1, name: 'Tầng 1', sort: 1 }] })
    const res = await fetchAreas(2)
    expect(res).toEqual([{ id: 1, name: 'Tầng 1', sort: 1 }])
  })

  it('createArea gửi đúng method/body', async () => {
    webMock.mockResolvedValue({ id: 1, name: 'Tầng 1', sort: 1 })
    await createArea(2, { name: 'Tầng 1' })
    expect(webMock).toHaveBeenCalledWith('/branches/2/areas', {
      method: 'POST',
      body: JSON.stringify({ name: 'Tầng 1' }),
    })
  })

  it('updateArea gửi đúng method/body', async () => {
    webMock.mockResolvedValue({ id: 1, name: 'Tầng 2', sort: 1 })
    await updateArea(2, 1, { name: 'Tầng 2' })
    expect(webMock).toHaveBeenCalledWith('/branches/2/areas/1', {
      method: 'PUT',
      body: JSON.stringify({ name: 'Tầng 2' }),
    })
  })

  it('reorderAreas gửi đúng ids', async () => {
    webMock.mockResolvedValue([])
    await reorderAreas(2, [3, 1, 2])
    expect(webMock).toHaveBeenCalledWith('/branches/2/areas/reorder', {
      method: 'POST',
      body: JSON.stringify({ ids: [3, 1, 2] }),
    })
  })

  it('deleteArea gọi DELETE', async () => {
    webMock.mockResolvedValue(undefined)
    await deleteArea(2, 1)
    expect(webMock).toHaveBeenCalledWith('/branches/2/areas/1', { method: 'DELETE' })
  })
})
