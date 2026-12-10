import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import BulkPriceView from '@/views/admin/BulkPriceView.vue'
import * as bulk from '@/lib/bulkPrice'
import * as cats from '@/lib/categories'
import * as menu from '@/lib/menuItems'

vi.mock('@/lib/bulkPrice', async (orig) => ({
  ...(await orig<typeof import('@/lib/bulkPrice')>()),
  submitBulkPrice: vi.fn<typeof bulk.submitBulkPrice>(),
}))
vi.mock('@/lib/categories', () => ({ fetchCategories: vi.fn<typeof cats.fetchCategories>() }))
vi.mock('@/lib/menuItems', () => ({ fetchMenuItems: vi.fn<typeof menu.fetchMenuItems>() }))

const submit = vi.mocked(bulk.submitBulkPrice)
const result = (applied: boolean): bulk.BulkResult => ({
  applied,
  changes: [{ item_id: 1, name: 'Phở', old_price: 50000, new_price: 55000, kept_branches: 2 }],
  skipped: [{ item_id: 2, name: 'Trà', reason: 'Giá mới không hợp lệ.' }],
})

async function mountIt() {
  const w = mount(BulkPriceView)
  await flushPromises()
  return w
}
const btn = (w: Awaited<ReturnType<typeof mountIt>>, text: string) =>
  w.findAll('button').find((b) => b.text() === text)!

describe('validateBulk / buildBulkPayload', () => {
  it('bắt lỗi giá trị và phạm vi', () => {
    const base = bulk.emptyBulkInput()
    expect(bulk.validateBulk(base).value).toBeDefined()
    expect(bulk.validateBulk({ ...base, mode: 'amount', value: '1.5' }).value).toBeDefined()
    expect(bulk.validateBulk({ ...base, value: '0' }).value).toBeDefined()
    expect(bulk.validateBulk({ ...base, value: '10', scope: 'category' }).scope).toBeDefined()
    expect(bulk.validateBulk({ ...base, value: '10', scope: 'items' }).scope).toBeDefined()
    expect(bulk.validateBulk({ ...base, value: '-10' })).toEqual({})
  })

  it('payload chỉ kèm trường theo phạm vi', () => {
    const base = { ...bulk.emptyBulkInput(), value: '-5' }
    expect(bulk.buildBulkPayload(base, false)).toEqual({
      mode: 'percent',
      value: -5,
      scope: 'all',
      apply: false,
    })
    expect(bulk.buildBulkPayload({ ...base, scope: 'items', item_ids: [3] }, true)).toMatchObject({
      item_ids: [3],
      apply: true,
    })
  })
})

describe('BulkPriceView', () => {
  beforeEach(() => {
    submit.mockReset()
    vi.mocked(cats.fetchCategories).mockResolvedValue([])
    vi.mocked(menu.fetchMenuItems).mockResolvedValue([])
  })

  it('xem trước hiện bảng đổi giá + món bỏ qua, rồi áp dụng gửi apply=true', async () => {
    submit.mockResolvedValueOnce(result(false)).mockResolvedValueOnce(result(true))
    const w = await mountIt()
    expect(btn(w, 'Áp dụng').attributes('disabled')).toBeDefined()
    await w.find('#sora-bulk-value').setValue('10')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(submit.mock.calls[0]![1]).toBe(false)
    expect(w.text()).toContain('55.000 đ')
    expect(w.text()).toContain('2 chi nhánh')
    expect(w.text()).toContain('Trà: Giá mới không hợp lệ.')
    await btn(w, 'Áp dụng').trigger('click')
    await flushPromises()
    expect(submit.mock.calls[1]![1]).toBe(true)
    expect(w.text()).toContain('Đã áp dụng cho 1 món.')
  })

  it('giá trị sai không gọi API; sửa ô xóa bản xem trước', async () => {
    const w = await mountIt()
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(submit).not.toHaveBeenCalled()
    expect(w.text()).toContain('Vui lòng nhập một số.')
    submit.mockResolvedValue(result(false))
    await w.find('#sora-bulk-value').setValue('5')
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(w.text()).toContain('Giá cũ')
    await w.find('#sora-bulk-value').setValue('6')
    expect(w.text()).not.toContain('Giá cũ')
  })
})
