import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import BranchHoursDialog from '@/components/admin/BranchHoursDialog.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/branchHours'
import type { Branch } from '@/lib/branches'

vi.mock('@/lib/branchHours', async (orig) => {
  const actual = await orig<typeof import('@/lib/branchHours')>()
  return {
    ...actual,
    fetchBranchHours: vi.fn<typeof actual.fetchBranchHours>(),
    saveBranchHours: vi.fn<typeof actual.saveBranchHours>(),
  }
})
const fetchMock = vi.mocked(lib.fetchBranchHours)
const saveMock = vi.mocked(lib.saveBranchHours)

const branch: Branch = {
  id: 7,
  code: 'sora-q1',
  name: 'Sora Q1',
  address: null,
  phone: null,
  status: 'active',
  ordering_enabled: true,
  auto_confirm: false,
  kitchen_alert_minutes: 15,
}
const hours = (over: Partial<lib.BranchHours> = {}): lib.BranchHours => ({
  opening_hours: {
    mon: [{ open: '08:00', close: '22:00' }],
    tue: [],
    wed: [],
    thu: [],
    fri: [],
    sat: [],
    sun: [],
  },
  holidays: ['2027-01-01'],
  open: true,
  next_open: null,
  ...over,
})

async function open(canEdit: boolean) {
  const w = mount(BranchHoursDialog, { props: { branch, canEdit } })
  await flushPromises()
  return w
}

describe('lib/branchHours', () => {
  it('validateHours bắt ca trùng giờ, chồng nhau và ngày nghỉ sai', () => {
    const f = lib.hoursToForm(hours())
    expect(lib.validateHours(f)).toEqual({})
    f.days.mon = [
      { open: '08:00', close: '12:00' },
      { open: '11:00', close: '14:00' },
    ]
    expect(lib.validateHours(f)['opening_hours.mon']).toBeDefined()
    f.days.mon = [{ open: '08:00', close: '08:00' }]
    expect(lib.validateHours(f)['opening_hours.mon']).toBeDefined()
    f.days.mon = [{ open: '18:00', close: '02:00' }]
    expect(lib.validateHours(f)).toEqual({})
    f.holidays = ['2027-02-30']
    expect(lib.validateHours(f).holidays).toBeDefined()
  })

  it('buildHoursPayload: chưa cấu hình gửi null, ngày nghỉ bỏ trùng và sắp xếp', () => {
    const f = lib.hoursToForm(hours({ opening_hours: null }))
    f.holidays = ['2027-02-07', '2027-01-01', '2027-01-01']
    expect(lib.buildHoursPayload(f)).toEqual({ opening_hours: null, holidays: ['2027-01-01', '2027-02-07'] })
  })
})

describe('BranchHoursDialog', () => {
  beforeEach(() => {
    fetchMock.mockReset()
    saveMock.mockReset()
    fetchMock.mockResolvedValue(hours())
  })

  it('Owner thấy ca, ngày nghỉ và lưu được', async () => {
    saveMock.mockResolvedValue(hours())
    const w = await open(true)
    expect(w.find('[data-testid=day-mon]').text()).toContain('Thứ Hai')
    expect(w.find('[data-testid=day-tue]').text()).toContain('Nghỉ cả ngày')
    expect(w.findAll('[data-testid=holiday]')).toHaveLength(1)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(saveMock).toHaveBeenCalledTimes(1)
    expect(w.emitted('saved')).toBeTruthy()
  })

  it('Manager chỉ xem: không có nút Lưu/Thêm ca', async () => {
    const w = await open(false)
    const labels = w.findAll('button').map((b) => b.text())
    expect(labels).not.toContain('Lưu')
    expect(labels).not.toContain('Thêm ca')
    expect(labels).toContain('Đóng')
  })

  it('thêm ngày nghỉ hợp lệ, từ chối ngày sai', async () => {
    const w = await open(true)
    const input = w.find('input[name=holiday]')
    await input.setValue('2027-02-07')
    await w.findAll('button').find((b) => b.text() === 'Thêm ngày nghỉ')!.trigger('click')
    expect(w.findAll('[data-testid=holiday]')).toHaveLength(2)
    await input.setValue('')
    await w.findAll('button').find((b) => b.text() === 'Thêm ngày nghỉ')!.trigger('click')
    expect(w.text()).toContain('YYYY-MM-DD')
  })

  it('không gửi khi sai phía client; lỗi 422 máy chủ hiện dưới ca', async () => {
    const w = await open(true)
    await w.findAll('button').find((b) => b.text() === 'Thêm ca')!.trigger('click')
    const day = w.find('[data-testid=day-mon]')
    const inputs = day.findAll('input[type=time]')
    await inputs[2]!.setValue('09:00')
    await inputs[3]!.setValue('09:00')
    await w.find('form').trigger('submit')
    expect(saveMock).not.toHaveBeenCalled()
    expect(day.text()).toContain('không được trùng')

    await inputs[3]!.setValue('12:00')
    // 08:00-22:00 chồng 09:00-12:00 → vẫn bị chặn phía client
    await w.find('form').trigger('submit')
    expect(saveMock).not.toHaveBeenCalled()

    saveMock.mockRejectedValue(
      new ApiError(422, 'Dữ liệu không hợp lệ.', {
        code: 'validation_failed',
        errors: { 'opening_hours.tue': ['Lỗi máy chủ.'] },
      }),
    )
    await w.findAll('button').filter((b) => b.text() === 'Xóa ca')[1]!.trigger('click')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(saveMock).toHaveBeenCalled()
    expect(w.find('[data-testid=day-tue]').text()).toContain('Lỗi máy chủ.')
  })
})
