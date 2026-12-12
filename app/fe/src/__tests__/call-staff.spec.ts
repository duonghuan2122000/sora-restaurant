import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import CallStaffSheet from '@/components/customer/CallStaffSheet.vue'
import { ApiError } from '@/lib/api'
import * as sr from '@/lib/serviceRequests'

const ok = { id: 1, type: 'call_staff' as const, note: null, status: 'pending' }

describe('nút gọi nhân viên (G-02)', () => {
  beforeEach(() => vi.restoreAllMocks())

  it('bấm Gọi phục vụ gửi đúng loại và báo đã gửi', async () => {
    const spy = vi.spyOn(sr, 'sendServiceRequest').mockResolvedValue(ok)
    const w = mount(CallStaffSheet, { props: { token: 'tok' } })
    await w.findAll('button')[0]!.trigger('click')
    await flushPromises()
    expect(spy).toHaveBeenCalledWith('tok', 'call_staff', undefined)
    expect(w.text()).toContain('Đã gửi yêu cầu')
  })

  it('loại Khác gửi kèm ghi chú; chưa nhập thì nút bị khóa', async () => {
    const spy = vi.spyOn(sr, 'sendServiceRequest').mockResolvedValue({ ...ok, type: 'other' })
    const w = mount(CallStaffSheet, { props: { token: 'tok' } })
    const other = w.findAll('button')[2]!
    expect(other.attributes('disabled')).toBeDefined()
    await w.find('textarea').setValue('Thêm ớt')
    await other.trigger('click')
    expect(spy).toHaveBeenCalledWith('tok', 'other', 'Thêm ớt')
  })

  it('trùng yêu cầu hiện thông báo thân thiện', async () => {
    vi.spyOn(sr, 'sendServiceRequest').mockRejectedValue(
      new ApiError(409, 'x', { code: 'duplicate_request' }),
    )
    const w = mount(CallStaffSheet, { props: { token: 'tok' } })
    await w.findAll('button')[0]!.trigger('click')
    await flushPromises()
    expect(w.text()).toContain('nhân viên sẽ tới ngay')
  })

  it('đóng phát sự kiện close', async () => {
    const w = mount(CallStaffSheet, { props: { token: 'tok' } })
    await w.findAll('button')[3]!.trigger('click')
    expect(w.emitted('close')).toBeTruthy()
  })
})
