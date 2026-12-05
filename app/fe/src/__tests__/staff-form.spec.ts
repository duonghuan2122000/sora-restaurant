import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import StaffFormDialog from '@/components/admin/StaffFormDialog.vue'
import { ApiError } from '@/lib/api'
import * as staff from '@/lib/staff'

vi.mock('@/lib/staff', async (orig) => {
  const actual = await orig<typeof import('@/lib/staff')>()
  return {
    ...actual,
    createStaff: vi.fn<typeof actual.createStaff>(),
    updateStaff: vi.fn<typeof actual.updateStaff>(),
  }
})
const createMock = vi.mocked(staff.createStaff)
const updateMock = vi.mocked(staff.updateStaff)

const branches = [
  { id: 1, code: 'q1', name: 'Sora Q1' },
  { id: 2, code: 'q3', name: 'Sora Q3' },
]
const saved = { id: 9 } as staff.StaffMember

function open(props: Record<string, unknown> = {}) {
  return mount(StaffFormDialog, { props: { branches, actorRole: 'owner', ...props } })
}

async function fillValid(w: ReturnType<typeof open>) {
  await w.find('input[name=name]').setValue('An')
  await w.find('input[name=email]').setValue('an@sora.test')
  await w.find('input[name=password]').setValue('matkhau123')
  await w.findAll('input[name=branches]')[0]!.setValue(true)
}

describe('StaffFormDialog', () => {
  beforeEach(() => {
    createMock.mockReset()
    updateMock.mockReset()
  })

  it('thiếu ô bắt buộc → lỗi dưới đúng ô, không gọi máy chủ', async () => {
    const w = open()
    await w.find('form').trigger('submit')
    expect(createMock).not.toHaveBeenCalled()
    expect(w.text()).toContain('Vui lòng nhập tên.')
    expect(w.text()).toContain('Mật khẩu tối thiểu 8 ký tự.')
    expect(w.text()).toContain('Chọn ít nhất một chi nhánh.')
  })

  it('lỗi 422 của máy chủ hiện đúng ô và giữ dữ liệu đã nhập', async () => {
    createMock.mockRejectedValue(
      new ApiError(422, 'Dữ liệu không hợp lệ.', {
        code: 'validation_failed',
        errors: { email: ['Email đã được sử dụng.'] },
      }),
    )
    const w = open()
    await fillValid(w)
    await w.find('form').trigger('submit')
    await flushPromises()
    const field = w.find('input[name=email]').element.closest('label')!
    expect(field.textContent).toContain('Email đã được sử dụng.')
    expect((w.find('input[name=name]').element as HTMLInputElement).value).toBe('An')
    expect(w.emitted('saved')).toBeUndefined()
  })

  it('tạo thành công phát sự kiện saved', async () => {
    createMock.mockResolvedValue(saved)
    const w = open()
    await fillValid(w)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(createMock).toHaveBeenCalledTimes(1)
    expect(w.emitted('saved')).toHaveLength(1)
  })

  it('chống bấm đúp: chỉ gửi một yêu cầu', async () => {
    createMock.mockReturnValue(new Promise(() => {}))
    const w = open()
    await fillValid(w)
    await w.find('form').trigger('submit')
    await w.find('form').trigger('submit')
    expect(createMock).toHaveBeenCalledTimes(1)
  })

  it('vai trò Bếp hiện ô Trạm bắt buộc', async () => {
    const w = open()
    expect(w.find('select[name=station]').exists()).toBe(false)
    await w.find('select[name=role]').setValue('kitchen')
    expect(w.find('select[name=station]').exists()).toBe(true)
    await fillValid(w)
    await w.find('form').trigger('submit')
    expect(w.text()).toContain('Cần chọn trạm cho nhân viên bếp.')
  })

  it('Manager không có vai trò Quản lý; sửa thì không đổi được vai trò', async () => {
    const w = open({ actorRole: 'manager' })
    const options = w.findAll('select[name=role] option').map((o) => o.attributes('value'))
    expect(options).toEqual(['staff', 'kitchen'])
    const member = {
      id: 3,
      name: 'Lan',
      email: 'l@s.t',
      phone: null,
      role: 'staff',
      active: true,
      branches: [{ id: 1, code: 'q1', name: 'Sora Q1', station: null }],
    } as staff.StaffMember
    const edit = open({ actorRole: 'manager', member })
    expect(edit.find('select[name=role]').attributes('disabled')).toBeDefined()
    expect(edit.find('input[name=password]').exists()).toBe(false)
    updateMock.mockResolvedValue(saved)
    await edit.find('form').trigger('submit')
    await flushPromises()
    expect(updateMock).toHaveBeenCalledWith(3, expect.anything(), false)
  })
})
