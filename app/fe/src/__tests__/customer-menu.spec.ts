import { describe, expect, it } from 'vitest'
import { fakeCustomerMenu } from '@/lib/customerMenu'

describe('fakeCustomerMenu', () => {
  it('có ít nhất 2 danh mục, mỗi danh mục có ít nhất 1 món', () => {
    expect(fakeCustomerMenu.categories.length).toBeGreaterThanOrEqual(2)
    for (const category of fakeCustomerMenu.categories) {
      expect(category.items.length).toBeGreaterThanOrEqual(1)
    }
  })

  it('có ít nhất 1 món sold_out và cả hai trường hợp compare_price', () => {
    const items = fakeCustomerMenu.categories.flatMap((c) => c.items)
    expect(items.some((i) => i.sold_out)).toBe(true)
    expect(items.some((i) => typeof i.compare_price === 'number')).toBe(true)
    expect(items.some((i) => i.compare_price === null)).toBe(true)
  })
})
