import { describe, expect, it } from 'vitest'
import { lineKey, lineTotal, lineUnitPrice } from '@/lib/cartLine'

const sel = { itemId: 1, variantId: 2, toppingIds: [5, 3], note: 'ít cay' }

describe('giá dòng', () => {
  it('(biến thể + topping) × SL', () => {
    expect(lineUnitPrice(45000, [5000, 10000])).toBe(60000)
    expect(lineTotal(45000, [5000, 10000], 3)).toBe(180000)
  })
  it('không topping', () => expect(lineTotal(30000, [], 2)).toBe(60000))
})

describe('khóa gộp dòng', () => {
  it('không phụ thuộc thứ tự topping và khoảng trắng ghi chú', () => {
    expect(lineKey(sel)).toBe(lineKey({ ...sel, toppingIds: [3, 5], note: '  ít cay ' }))
  })
  it('khác bất kỳ thứ gì → khóa khác', () => {
    const k = lineKey(sel)
    expect(lineKey({ ...sel, itemId: 9 })).not.toBe(k)
    expect(lineKey({ ...sel, variantId: null })).not.toBe(k)
    expect(lineKey({ ...sel, toppingIds: [3] })).not.toBe(k)
    expect(lineKey({ ...sel, note: 'không hành' })).not.toBe(k)
  })
})
