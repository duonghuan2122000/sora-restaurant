import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { nextTick } from 'vue'
import { useCartStore } from '@/stores/cart'

const sel = { itemId: 1, variantId: null, toppingIds: [2, 3], note: '' }

describe('cart store', () => {
  beforeEach(() => {
    localStorage.clear()
    setActivePinia(createPinia())
  })

  it('gộp dòng cùng khóa (thứ tự topping, ghi chú trim)', () => {
    const c = useCartStore()
    c.add(sel)
    c.add({ ...sel, toppingIds: [3, 2], note: ' ' }, 2)
    expect(c.lines).toHaveLength(1)
    expect(c.count).toBe(3)
  })

  it('khác ghi chú thì tách dòng', () => {
    const c = useCartStore()
    c.add(sel)
    c.add({ ...sel, note: 'ít đá' })
    expect(c.lines).toHaveLength(2)
  })

  it('sửa, xóa, qty 0 xóa dòng, clear', () => {
    const c = useCartStore()
    c.add(sel)
    c.add({ ...sel, itemId: 2 })
    const k = c.lines[0]!.key
    c.setQty(k, 5)
    expect(c.lines[0]!.qty).toBe(5)
    c.setQty(k, 0)
    expect(c.lines).toHaveLength(1)
    c.clear()
    expect(c.count).toBe(0)
  })

  it('tải lại không mất giỏ (BR-12) và bỏ qua dữ liệu hỏng', async () => {
    const c = useCartStore()
    c.add(sel, 2)
    await nextTick()
    setActivePinia(createPinia())
    expect(useCartStore().count).toBe(2)
    localStorage.setItem('sora-cart', '{hỏng')
    setActivePinia(createPinia())
    expect(useCartStore().lines).toEqual([])
  })
})
