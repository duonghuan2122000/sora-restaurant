import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import OptionGroupListView from '@/views/admin/OptionGroupListView.vue'
import * as lib from '@/lib/optionGroups'

vi.mock('@/lib/optionGroups', async (orig) => {
  const actual = await orig<typeof import('@/lib/optionGroups')>()
  return {
    ...actual,
    fetchOptionGroups: vi.fn<typeof actual.fetchOptionGroups>(),
    setOptionSoldOut: vi.fn<typeof actual.setOptionSoldOut>(),
    deleteGroup: vi.fn<typeof actual.deleteGroup>(),
    reorderOptions: vi.fn<typeof actual.reorderOptions>(),
  }
})
const fetchMock = vi.mocked(lib.fetchOptionGroups)

const groups: lib.OptionGroup[] = [
  {
    id: 1,
    name: 'Mức đường',
    min_select: 1,
    max_select: 1,
    options: [
      { id: 10, name: '50%', price_delta: 0, sold_out: false, sort: 1 },
      { id: 11, name: '100%', price_delta: 5000, sold_out: true, sort: 2 },
    ],
  },
]
const btn = (w: ReturnType<typeof mount>, text: string) =>
  w.findAll('button').find((b) => b.text() === text)!

describe('validate', () => {
  it('nhóm: tên rỗng, min > max, âm', () => {
    expect(lib.validateGroup({ name: ' ', min_select: 0, max_select: 1 }).name).toBeDefined()
    expect(lib.validateGroup({ name: 'a', min_select: 3, max_select: 1 }).min_select).toBeDefined()
    expect(lib.validateGroup({ name: 'a', min_select: -1, max_select: 1 }).min_select).toBeDefined()
    expect(lib.validateGroup({ name: 'a', min_select: 0, max_select: 3 })).toEqual({})
  })
  it('lựa chọn: giá âm hoặc lẻ bị từ chối', () => {
    expect(lib.validateOption({ name: 'a', price_delta: -1 }).price_delta).toBeDefined()
    expect(lib.validateOption({ name: 'a', price_delta: 1.5 }).price_delta).toBeDefined()
    expect(lib.validateOption({ name: 'a', price_delta: 5000 })).toEqual({})
  })
  it('describeSelect', () => {
    expect(lib.describeSelect({ min_select: 1, max_select: 1 })).toBe('Chọn 1 (bắt buộc)')
    expect(lib.describeSelect({ min_select: 0, max_select: 3 })).toBe('Chọn 0–3 (tùy chọn)')
  })
})

describe('OptionGroupListView', () => {
  beforeEach(() => {
    fetchMock.mockReset()
    fetchMock.mockResolvedValue(groups)
    vi.mocked(lib.setOptionSoldOut).mockReset().mockResolvedValue(groups[0]!.options[0]!)
    vi.mocked(lib.deleteGroup).mockReset().mockResolvedValue(undefined)
    vi.mocked(lib.reorderOptions).mockReset().mockResolvedValue([])
  })

  it('hiện nhóm, lựa chọn, giá và nhãn hết hàng', async () => {
    const w = mount(OptionGroupListView)
    await flushPromises()
    expect(w.text()).toContain('Mức đường')
    expect(w.text()).toContain('Chọn 1 (bắt buộc)')
    expect(w.findAll('[data-testid="option-row"]')).toHaveLength(2)
    expect(w.text()).toContain('Hết hàng')
  })

  it('trống thì báo chưa có nhóm', async () => {
    fetchMock.mockResolvedValue([])
    const w = mount(OptionGroupListView)
    await flushPromises()
    expect(w.find('[data-testid="empty"]').exists()).toBe(true)
  })

  it('đánh dấu hết hàng, đổi thứ tự và xóa nhóm gọi đúng API', async () => {
    const w = mount(OptionGroupListView)
    await flushPromises()
    await btn(w, 'Hết hàng').trigger('click')
    expect(lib.setOptionSoldOut).toHaveBeenCalledWith(1, 10, true)
    await flushPromises()
    await w.findAll('button[aria-label="Xuống"]')[0]!.trigger('click')
    expect(lib.reorderOptions).toHaveBeenCalledWith(1, [11, 10])
    await flushPromises()
    await btn(w, 'Xóa nhóm').trigger('click')
    await w.find('[role="alertdialog"]').findAll('button')[1]!.trigger('click')
    expect(lib.deleteGroup).toHaveBeenCalledWith(1)
  })
})
