import { beforeEach, describe, expect, it, vi } from 'vitest'
import * as client from '@/lib/api'
import { buildStaffQuery, emptyFilters, fetchBranches, fetchStaff } from '@/lib/staff'

vi.mock('@/lib/api', async (orig) => {
  const actual = await orig<typeof import('@/lib/api')>()
  return { ...actual, web: vi.fn<typeof actual.web>() }
})

const webMock = vi.mocked(client.web)

describe('buildStaffQuery', () => {
  it('bộ lọc rỗng: không có tham số', () => {
    expect(buildStaffQuery(emptyFilters())).toBe('')
  })
  it('gom đủ tham số, bỏ khoảng trắng thừa, trang 1 không gửi', () => {
    const q = buildStaffQuery({ role: 'staff', branch: 2, active: 'false', q: ' lan ', page: 1 })
    expect(q).toBe('?role=staff&branch=2&active=false&q=lan')
  })
  it('trang > 1 được gửi', () => {
    expect(buildStaffQuery({ ...emptyFilters(), page: 3 })).toBe('?page=3')
  })
})

describe('gọi API', () => {
  beforeEach(() => webMock.mockReset())

  it('fetchStaff gọi GET /users kèm bộ lọc', async () => {
    webMock.mockResolvedValue({ data: [], page: 1, per_page: 20, total: 0 })
    await fetchStaff({ ...emptyFilters(), role: 'kitchen' })
    expect(webMock).toHaveBeenCalledWith('/users?role=kitchen')
  })
  it('fetchBranches nhận mảng hoặc {data}', async () => {
    webMock.mockResolvedValueOnce([{ id: 1, code: 'a', name: 'A' }])
    expect(await fetchBranches()).toHaveLength(1)
    webMock.mockResolvedValueOnce({ data: [{ id: 2, code: 'b', name: 'B' }] })
    expect((await fetchBranches())[0]!.id).toBe(2)
    expect(webMock).toHaveBeenCalledWith('/branches')
  })
})
