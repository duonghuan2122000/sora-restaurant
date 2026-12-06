import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import BranchSettingsDialog from '@/components/admin/BranchSettingsDialog.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/branches'
import type { Branch, BranchSettings } from '@/lib/branches'

vi.mock('@/lib/branches', async (orig) => {
  const actual = await orig<typeof import('@/lib/branches')>()
  return {
    ...actual,
    fetchBranchSettings: vi.fn<typeof actual.fetchBranchSettings>(),
    saveBranchSettings: vi.fn<typeof actual.saveBranchSettings>(),
  }
})
const fetchMock = vi.mocked(lib.fetchBranchSettings)
const saveMock = vi.mocked(lib.saveBranchSettings)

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
const settings = (over: Partial<BranchSettings> = {}): BranchSettings => ({
  ordering_enabled: true,
  auto_confirm: false,
  kitchen_alert_minutes: 15,
  ...over,
})

async function open(canEdit: boolean) {
  const w = mount(BranchSettingsDialog, { props: { branch, canEdit } })
  await flushPromises()
  return w
}

describe('lib/branches validateBranchSettings', () => {
  it('chấp nhận ngưỡng 1–240, từ chối ngoài khoảng và không nguyên', () => {
    expect(lib.validateBranchSettings(settings())).toEqual({})
    expect(lib.validateBranchSettings(settings({ kitchen_alert_minutes: 0 })).kitchen_alert_minutes).toBeDefined()
    expect(lib.validateBranchSettings(settings({ kitchen_alert_minutes: 241 })).kitchen_alert_minutes).toBeDefined()
    expect(lib.validateBranchSettings(settings({ kitchen_alert_minutes: 1.5 })).kitchen_alert_minutes).toBeDefined()
    expect(lib.validateBranchSettings(settings({ kitchen_alert_minutes: 240 }))).toEqual({})
  })
})

describe('BranchSettingsDialog', () => {
  beforeEach(() => {
    fetchMock.mockReset()
    saveMock.mockReset()
    fetchMock.mockResolvedValue(settings())
  })

  it('Owner thấy cấu hình hiện tại và lưu được', async () => {
    saveMock.mockResolvedValue(settings({ kitchen_alert_minutes: 20 }))
    const w = await open(true)
    const input = w.find('input[name=kitchen_alert_minutes]')
    expect((input.element as HTMLInputElement).value).toBe('15')
    await input.setValue(20)
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(saveMock).toHaveBeenCalledTimes(1)
    expect(w.emitted('saved')).toBeTruthy()
  })

  it('Manager chỉ xem: không có nút Lưu, các ô bị disable', async () => {
    const w = await open(false)
    const labels = w.findAll('button').map((b) => b.text())
    expect(labels).not.toContain('Lưu')
    expect(labels).toContain('Đóng')
    expect((w.find('input[name=kitchen_alert_minutes]').element as HTMLInputElement).disabled).toBe(true)
  })

  it('không gửi khi ngưỡng sai phía client; lỗi 422 máy chủ hiện dưới ô', async () => {
    const w = await open(true)
    const input = w.find('input[name=kitchen_alert_minutes]')
    await input.setValue(0)
    await w.find('form').trigger('submit')
    expect(saveMock).not.toHaveBeenCalled()
    expect(w.text()).toContain('1 đến 240')

    await input.setValue(30)
    saveMock.mockRejectedValue(
      new ApiError(422, 'Dữ liệu không hợp lệ.', {
        code: 'validation_failed',
        errors: { kitchen_alert_minutes: ['Lỗi máy chủ.'] },
      }),
    )
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(saveMock).toHaveBeenCalled()
    expect(w.text()).toContain('Lỗi máy chủ.')
  })
})
