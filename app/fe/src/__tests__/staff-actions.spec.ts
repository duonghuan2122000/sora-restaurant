import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import StaffListView from '@/views/admin/StaffListView.vue'
import StaffConfirmDialog from '@/components/admin/StaffConfirmDialog.vue'
import StaffPasswordDialog from '@/components/admin/StaffPasswordDialog.vue'
import { ApiError } from '@/lib/api'
import * as staff from '@/lib/staff'
import { useAuthStore } from '@/stores/auth'

vi.mock('@/lib/staff', async (orig) => {
  const actual = await orig<typeof import('@/lib/staff')>()
  return {
    ...actual,
    fetchStaff: vi.fn<typeof actual.fetchStaff>(),
    fetchBranches: vi.fn<typeof actual.fetchBranches>(),
    setStaffActive: vi.fn<typeof actual.setStaffActive>(),
    resetStaffPassword: vi.fn<typeof actual.resetStaffPassword>(),
  }
})

const mk = (id: number, role: staff.StaffMember['role'], active = true): staff.StaffMember => ({
  id,
  name: `NV${id}`,
  email: `nv${id}@s.t`,
  phone: null,
  role,
  active,
  branches: [],
})

async function mountAs(role: 'owner' | 'manager', rows: staff.StaffMember[]) {
  setActivePinia(createPinia())
  const auth = useAuthStore()
  auth.user = { id: 1, name: 'Tôi', email: null, phone: null, role, branches: [] }
  vi.mocked(staff.fetchStaff).mockResolvedValue({
    data: rows,
    page: 1,
    per_page: 20,
    total: rows.length,
  })
  vi.mocked(staff.fetchBranches).mockResolvedValue([])
  const w = mount(StaffListView)
  await flushPromises()
  return w
}

describe('Thao tác nhân viên trong danh sách', () => {
  beforeEach(() => vi.mocked(staff.setStaffActive).mockReset())

  it('không có thao tác cho Owner và chính mình; Manager không đụng Manager', async () => {
    const w = await mountAs('manager', [
      mk(1, 'manager'),
      mk(2, 'manager'),
      mk(3, 'staff'),
      mk(4, 'owner'),
    ])
    const rows = w.findAll('[data-testid=staff-row]')
    expect(rows.map((r) => r.find('.sora-staff__actions').exists())).toEqual([
      false,
      false,
      true,
      false,
    ])
  })

  it('khóa có hộp xác nhận và cập nhật dòng tại chỗ', async () => {
    vi.mocked(staff.setStaffActive).mockResolvedValue(mk(3, 'staff', false))
    const w = await mountAs('owner', [mk(3, 'staff')])
    const khoa = w.findAll('.sora-staff__actions button').find((b) => b.text() === 'Khóa')!
    await khoa.trigger('click')
    expect(staff.setStaffActive).not.toHaveBeenCalled()
    const ok = w.findAll('[role=alertdialog] button').find((b) => b.text() === 'Khóa')!
    await ok.trigger('click')
    await flushPromises()
    expect(staff.setStaffActive).toHaveBeenCalledWith(3, false)
    expect(w.find('[data-testid=staff-row]').text()).toContain('Đã khóa')
    expect(w.text()).toContain('Đã khóa tài khoản.')
    expect(w.find('[role=alertdialog]').exists()).toBe(false)
  })
})

describe('StaffPasswordDialog', () => {
  const member = mk(3, 'staff')
  beforeEach(() => vi.mocked(staff.resetStaffPassword).mockReset())

  it('mật khẩu ngắn hoặc không khớp → lỗi ở đúng ô', async () => {
    const w = mount(StaffPasswordDialog, { props: { member } })
    await w.find('input[name=password]').setValue('ngan')
    await w.find('form').trigger('submit')
    expect(w.text()).toContain('Mật khẩu tối thiểu 8 ký tự.')
    await w.find('input[name=password]').setValue('matkhau123')
    await w.find('input[name=again]').setValue('khac')
    await w.find('form').trigger('submit')
    expect(w.text()).toContain('Mật khẩu nhập lại không khớp.')
    expect(staff.resetStaffPassword).not.toHaveBeenCalled()
  })

  it('thành công → gọi API, xóa mật khẩu khỏi ô và phát done', async () => {
    vi.mocked(staff.resetStaffPassword).mockResolvedValue(member)
    const w = mount(StaffPasswordDialog, { props: { member } })
    await w.find('input[name=password]').setValue('matkhau123')
    await w.find('input[name=again]').setValue('matkhau123')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(staff.resetStaffPassword).toHaveBeenCalledWith(3, 'matkhau123')
    expect((w.find('input[name=password]').element as HTMLInputElement).value).toBe('')
    expect(w.emitted('done')).toHaveLength(1)
  })
})

describe('StaffConfirmDialog', () => {
  it('thao tác lỗi → hiện thông báo tiếng Việt, không đóng hộp', async () => {
    const w = mount(StaffConfirmDialog, {
      props: {
        title: 'Khóa',
        message: 'm',
        confirmLabel: 'OK',
        action: async () => {
          throw new ApiError(403, 'Bạn không có quyền.', {})
        },
      },
    })
    await w
      .findAll('button')
      .find((b) => b.text() === 'OK')!
      .trigger('click')
    await flushPromises()
    expect(w.text()).toContain('Bạn không có quyền.')
    expect(w.emitted('done')).toBeUndefined()
  })
})
