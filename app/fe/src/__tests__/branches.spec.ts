import { beforeEach, describe, expect, it, vi } from 'vitest'
import * as api from '@/lib/api'
import {
  buildBranchPayload,
  createBranch,
  emptyBranchInput,
  fetchBranchList,
  updateBranch,
  validateBranch,
} from '@/lib/branches'

vi.mock('@/lib/api', async (orig) => {
  const actual = await orig<typeof import('@/lib/api')>()
  return { ...actual, web: vi.fn<typeof actual.web>() }
})
const webMock = vi.mocked(api.web)

const valid = { code: 'sora-q1', name: 'Sora Q1', address: '1 Lê Lợi', phone: '0900000001' }

describe('validateBranch', () => {
  it('hợp lệ → không lỗi', () => {
    expect(validateBranch(valid)).toEqual({})
  })
  it('rỗng → lỗi mã và tên', () => {
    const e = validateBranch(emptyBranchInput())
    expect(Object.keys(e).sort()).toEqual(['code', 'name'])
  })
  it.each(['Sora Q1', 'sora/q1', '-sora', 'sora-', 'ab', 'sora_q1'])('mã sai dạng: %s', (code) => {
    expect(validateBranch({ ...valid, code }).code).toBeDefined()
  })
  it('mã quá dài, tên quá dài, địa chỉ quá dài, SĐT sai', () => {
    const e = validateBranch({
      code: 'a'.repeat(51),
      name: 'n'.repeat(101),
      address: 'x'.repeat(256),
      phone: '12ab',
    })
    expect(Object.keys(e).sort()).toEqual(['address', 'code', 'name', 'phone'])
  })
  it('SĐT có + đầu hợp lệ, trống hợp lệ', () => {
    expect(validateBranch({ ...valid, phone: '+84900000001' })).toEqual({})
    expect(validateBranch({ ...valid, phone: '', address: '' })).toEqual({})
  })
})

describe('buildBranchPayload', () => {
  it('ô trống gửi null, cắt khoảng trắng', () => {
    expect(buildBranchPayload({ code: ' sora-q1 ', name: ' A ', address: ' ', phone: '' })).toEqual({
      code: 'sora-q1',
      name: 'A',
      address: null,
      phone: null,
    })
  })
})

describe('gọi API', () => {
  beforeEach(() => webMock.mockReset())

  it('fetchBranchList nhận mảng hoặc {data}', async () => {
    webMock.mockResolvedValueOnce([{ id: 1 }])
    expect(await fetchBranchList()).toHaveLength(1)
    webMock.mockResolvedValueOnce({ data: [{ id: 2 }] })
    expect(await fetchBranchList()).toEqual([{ id: 2 }])
    expect(webMock).toHaveBeenCalledWith('/branches')
  })
  it('createBranch POST /branches', async () => {
    webMock.mockResolvedValue({ id: 3 })
    await createBranch(valid)
    expect(webMock).toHaveBeenCalledWith('/branches', {
      method: 'POST',
      body: JSON.stringify(buildBranchPayload(valid)),
    })
  })
  it('updateBranch PUT /branches/{id}', async () => {
    webMock.mockResolvedValue({ id: 3 })
    await updateBranch(3, valid)
    expect(webMock).toHaveBeenCalledWith('/branches/3', {
      method: 'PUT',
      body: JSON.stringify(buildBranchPayload(valid)),
    })
  })
})
