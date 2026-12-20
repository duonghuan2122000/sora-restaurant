import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import ItemDetailSheet from '@/components/customer/ItemDetailSheet.vue'
import { withWindows } from '@/lib/customerMenu'
import { lineProblem, unitPrice, validateSelection } from '@/lib/itemDetail'
import { fakeCustomerMenu } from './fixtures/menu'

const item = fakeCustomerMenu.categories[1]!.items[0]! // Bún bò: nhóm Size bắt buộc 1, nhóm Thêm 0–2
const sel = { itemId: item.id, variantId: null, toppingIds: [] as number[], note: '' }

describe('chi tiết món (F-09)', () => {
  it('kiểm min/max từng nhóm, tùy chọn hết và ghi chú ≤ 200', () => {
    expect(validateSelection(item, sel)).toEqual(['Size: chọn ít nhất 1.'])
    expect(validateSelection(item, { ...sel, toppingIds: [1] })).toEqual([])
    expect(validateSelection(item, { ...sel, toppingIds: [1, 2] })).toHaveLength(1)
    expect(validateSelection(item, { ...sel, toppingIds: [1, 99] })).toHaveLength(1)
    expect(validateSelection(item, { ...sel, toppingIds: [1], note: 'a'.repeat(201) })).toHaveLength(1)
  })

  it('tính giá = giá món + tùy chọn', () => {
    expect(unitPrice(item, [2, 11, 12])).toBe(59000 + 10000 + 18000)
  })

  it('lý do dòng không gọi được, gồm khung giờ theo giờ VN (BR-01, BR-08)', () => {
    const ok = { ...sel, toppingIds: [1] }
    expect(lineProblem(item, ok)).toBeNull()
    expect(lineProblem(undefined, ok)).toBe('Món không còn trong menu')
    expect(lineProblem({ ...item, sold_out: true }, ok)).toBe('Món vừa hết')
    const menu = {
      categories: [{ id: 1, name: 'c', items: [{ ...item, window: ['22:00', '02:00'] as [string, string] }] }],
    }
    const at = (utc: string) => withWindows(menu, new Date(utc)).categories[0]!.items[0]!
    expect(lineProblem(at('2026-12-21T18:00:00Z'), ok)).toBeNull() // 01:00 VN
    expect(lineProblem(at('2026-12-21T05:00:00Z'), ok)).toBe('Chỉ bán từ 22:00 đến 02:00') // 12:00 VN
  })

  it('không thêm khi thiếu nhóm bắt buộc; thêm đúng lựa chọn và số lượng', async () => {
    const w = mount(ItemDetailSheet, { props: { item } })
    await w.get('[data-test=add]').trigger('click')
    expect(w.emitted('add')).toBeUndefined()
    expect(w.text()).toContain('Size: chọn ít nhất 1.')
    await w.findAll('input[type=radio]')[1]!.trigger('change')
    await w.findAll('input[type=checkbox]')[0]!.trigger('change')
    await w.get('textarea').setValue('  ít cay ')
    await w.get('[aria-label=Tăng]').trigger('click')
    await w.get('[data-test=add]').trigger('click')
    expect(w.emitted('add')![0]).toEqual([
      { itemId: 201, variantId: null, toppingIds: [2, 11], note: 'ít cay' },
      2,
    ])
  })
})
