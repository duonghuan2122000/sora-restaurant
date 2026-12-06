import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import AreaFormDialog from '@/components/admin/AreaFormDialog.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/areas'

vi.mock('@/lib/areas', async (orig) => {
  const actual = await orig<typeof import('@/lib/areas')>()
  return {
    ...actual,
    createArea: vi.fn<typeof actual.createArea>(),
    updateArea: vi.fn<typeof actual.updateArea>(),
  }
})
const createMock = vi.mocked(lib.createArea)
const updateMock = vi.mocked(lib.updateArea)

const existing: lib.Area = { id: 5, name: 'Tầng 1', sort: 1 }

describe('AreaFormDialog', () => {
  beforeEach(() => {
    createMock.mockReset()
    updateMock.mockReset()
  })

  it('tên rỗng → lỗi dưới ô, không gọi máy chủ', async () => {
    const w = mount(AreaFormDialog, { props: { branchId: 2 } })
    await w.find('form').trigger('submit')
    expect(createMock).not.toHaveBeenCalled()
    expect(w.text()).toContain('Vui lòng nhập tên khu vực.')
  })

  it('tên quá 60 ký tự → lỗi dưới ô', async () => {
    const w = mount(AreaFormDialog, { props: { branchId: 2 } })
    await w.find('input[name=name]').setValue('a'.repeat(61))
    await w.find('form').trigger('submit')
    expect(createMock).not.toHaveBeenCalled()
    expect(w.text()).toContain('Tên khu vực tối đa 60 ký tự.')
  })

  it('hợp lệ → gọi createArea với branchId đúng', async () => {
    createMock.mockResolvedValue({ id: 9, name: 'Sân vườn', sort: 2 })
    const w = mount(AreaFormDialog, { props: { branchId: 2 } })
    await w.find('input[name=name]').setValue('Sân vườn')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(createMock).toHaveBeenCalledWith(2, { name: 'Sân vườn' })
    expect(w.emitted('saved')).toHaveLength(1)
  })

  it('lỗi 422 trùng tên hiện đúng ô và giữ dữ liệu đã nhập', async () => {
    createMock.mockRejectedValue(
      new ApiError(422, 'Dữ liệu không hợp lệ.', {
        code: 'validation_failed',
        errors: { name: ['Tên khu vực đã tồn tại.'] },
      }),
    )
    const w = mount(AreaFormDialog, { props: { branchId: 2 } })
    await w.find('input[name=name]').setValue('Tầng 1')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('Tên khu vực đã tồn tại.')
    expect((w.find('input[name=name]').element as HTMLInputElement).value).toBe('Tầng 1')
  })

  it('lỗi 403 hiện thông báo chung', async () => {
    createMock.mockRejectedValue(new ApiError(403, 'Bạn không có quyền.', { code: 'forbidden' }))
    const w = mount(AreaFormDialog, { props: { branchId: 2 } })
    await w.find('input[name=name]').setValue('Tầng 1')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.find('[role=alert]').text()).toContain('Bạn không có quyền.')
  })

  it('bấm lưu liên tục chỉ gửi một yêu cầu', async () => {
    let done!: (a: lib.Area) => void
    createMock.mockReturnValue(new Promise((r) => (done = r)))
    const w = mount(AreaFormDialog, { props: { branchId: 2 } })
    await w.find('input[name=name]').setValue('Tầng 1')
    await w.find('form').trigger('submit')
    await w.find('form').trigger('submit')
    expect(createMock).toHaveBeenCalledTimes(1)
    expect(w.find('button[type=submit]').attributes('disabled')).toBeDefined()
    done(existing)
    await flushPromises()
    expect(w.emitted('saved')).toHaveLength(1)
  })

  it('sửa: nạp sẵn dữ liệu, gọi updateArea với branchId + id đúng', async () => {
    updateMock.mockResolvedValue({ ...existing, name: 'Tầng 1 mới' })
    const w = mount(AreaFormDialog, { props: { branchId: 2, area: existing } })
    expect((w.find('input[name=name]').element as HTMLInputElement).value).toBe('Tầng 1')
    await w.find('input[name=name]').setValue('Tầng 1 mới')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(updateMock).toHaveBeenCalledWith(2, 5, { name: 'Tầng 1 mới' })
    expect(w.emitted('saved')).toHaveLength(1)
  })

  it('bấm Hủy phát sự kiện close', async () => {
    const w = mount(AreaFormDialog, { props: { branchId: 2 } })
    await w.find('button[type=button]').trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
  })
})
