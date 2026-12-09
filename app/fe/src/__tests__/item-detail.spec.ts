import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import ItemDetailSheet from '@/components/customer/ItemDetailSheet.vue'
import { fakeCustomerMenu } from '@/lib/customerMenu'
import { unitPrice, validateSelection } from '@/lib/itemDetail'

const item = fakeCustomerMenu.categories[1]!.items[0]! // Bún bò: 2 biến thể, 2 topping, max 2
const sel = { itemId: item.id, variantId: null, toppingIds: [] as number[], note: '' }

describe('chi tiết món (F-09)', () => {
  it('bắt buộc chọn biến thể, kiểm tra min/max topping và ghi chú ≤ 200', () => {
    expect(validateSelection(item, sel)).toContain('Vui lòng chọn một biến thể.')
    expect(validateSelection(item, { ...sel, variantId: 1 })).toEqual([])
    expect(validateSelection({ ...item, topping_min: 1 }, { ...sel, variantId: 1 })).toHaveLength(1)
    const one = { ...item, topping_max: 1 }
    expect(validateSelection(one, { ...sel, variantId: 1, toppingIds: [11, 12] })).toHaveLength(1)
    expect(validateSelection(item, { ...sel, variantId: 1, note: 'a'.repeat(201) })).toHaveLength(1)
  })

  it('tính giá = biến thể + topping', () => {
    expect(unitPrice(item, 2, [11, 12])).toBe(69000 + 18000)
  })

  it('không thêm khi thiếu biến thể; thêm đúng lựa chọn và số lượng', async () => {
    const w = mount(ItemDetailSheet, { props: { item } })
    await w.get('[data-test=add]').trigger('click')
    expect(w.emitted('add')).toBeUndefined()
    expect(w.text()).toContain('Vui lòng chọn một biến thể.')
    await w.findAll('input[type=radio]')[1]!.setValue(true)
    await w.findAll('input[type=checkbox]')[0]!.setValue(true)
    await w.get('textarea').setValue('  ít cay ')
    await w.get('[aria-label=Tăng]').trigger('click')
    await w.get('[data-test=add]').trigger('click')
    expect(w.emitted('add')![0]).toEqual([
      { itemId: 201, variantId: 2, toppingIds: [11], note: 'ít cay' },
      2,
    ])
  })
})
