import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import BranchFormDialog from '@/components/admin/BranchFormDialog.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/branches'

vi.mock('@/lib/branches', async (orig) => {
  const actual = await orig<typeof import('@/lib/branches')>()
  return {
    ...actual,
    createBranch: vi.fn<typeof actual.createBranch>(),
    updateBranch: vi.fn<typeof actual.updateBranch>(),
  }
})
const createMock = vi.mocked(lib.createBranch)
const updateMock = vi.mocked(lib.updateBranch)

const existing: lib.Branch = {
  id: 5,
  code: 'sora-q1',
  name: 'Sora Q1',
  address: '1 Lê Lợi',
  phone: null,
  status: 'active',
  ordering_enabled: true,
  auto_confirm: false,
  kitchen_alert_minutes: 15,
}

async function fillValid(w: ReturnType<typeof mount>) {
  await w.find('input[name=code]').setValue('sora-q9')
  await w.find('input[name=name]').setValue('Sora Q9')
}

describe('BranchFormDialog', () => {
  beforeEach(() => {
    createMock.mockReset()
    updateMock.mockReset()
  })

  it('thiếu ô bắt buộc → lỗi dưới ô, không gọi máy chủ', async () => {
    const w = mount(BranchFormDialog)
    await w.find('form').trigger('submit')
    expect(createMock).not.toHaveBeenCalled()
    expect(w.text()).toContain('Vui lòng nhập mã chi nhánh.')
    expect(w.text()).toContain('Vui lòng nhập tên chi nhánh.')
  })

  it('mã sai dạng báo lỗi ngay ở ô mã', async () => {
    const w = mount(BranchFormDialog)
    await w.find('input[name=code]').setValue('Sora Q1')
    await w.find('input[name=name]').setValue('A')
    await w.find('form').trigger('submit')
    expect(createMock).not.toHaveBeenCalled()
    expect(w.text()).toContain('Mã chỉ gồm chữ thường')
  })

  it('lỗi 422 hiện đúng ô và giữ dữ liệu đã nhập', async () => {
    createMock.mockRejectedValue(
      new ApiError(422, 'Dữ liệu không hợp lệ.', {
        code: 'validation_failed',
        errors: { code: ['Mã chi nhánh đã tồn tại.'] },
      }),
    )
    const w = mount(BranchFormDialog)
    await fillValid(w)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('Mã chi nhánh đã tồn tại.')
    expect((w.find('input[name=name]').element as HTMLInputElement).value).toBe('Sora Q9')
  })

  it('lỗi 403 hiện thông báo chung', async () => {
    createMock.mockRejectedValue(new ApiError(403, 'Bạn không có quyền.', { code: 'forbidden' }))
    const w = mount(BranchFormDialog)
    await fillValid(w)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.find('[role=alert]').text()).toContain('Bạn không có quyền.')
  })

  it('bấm lưu liên tục chỉ gửi một yêu cầu', async () => {
    let done!: (b: lib.Branch) => void
    createMock.mockReturnValue(new Promise((r) => (done = r)))
    const w = mount(BranchFormDialog)
    await fillValid(w)
    await w.find('form').trigger('submit')
    await w.find('form').trigger('submit')
    expect(createMock).toHaveBeenCalledTimes(1)
    expect(w.find('button[type=submit]').attributes('disabled')).toBeDefined()
    done(existing)
    await flushPromises()
    expect(w.emitted('saved')).toHaveLength(1)
  })

  it('sửa: nạp sẵn dữ liệu, ô trống gửi lên để xóa', async () => {
    updateMock.mockResolvedValue(existing)
    const w = mount(BranchFormDialog, { props: { branch: existing } })
    expect((w.find('input[name=code]').element as HTMLInputElement).value).toBe('sora-q1')
    expect((w.find('input[name=address]').element as HTMLInputElement).value).toBe('1 Lê Lợi')
    await w.find('input[name=address]').setValue('')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(updateMock).toHaveBeenCalledWith(5, expect.objectContaining({ address: '' }))
    expect(w.emitted('saved')).toHaveLength(1)
  })
})
