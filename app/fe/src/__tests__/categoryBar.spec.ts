import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import CategoryBar from '@/components/customer/CategoryBar.vue'
import { fakeCustomerMenu } from '@/lib/customerMenu'

describe('CategoryBar (F-06)', () => {
  const props = { categories: fakeCustomerMenu.categories, modelValue: 1 }

  it('hiện nút theo thứ tự và đánh dấu danh mục đang chọn', () => {
    const w = mount(CategoryBar, { props })
    const btns = w.findAll('button')
    expect(btns.map((b) => b.text())).toEqual(['Khai vị', 'Món chính'])
    expect(btns[0]!.attributes('aria-current')).toBe('true')
    expect(btns[1]!.attributes('aria-current')).toBe('false')
  })

  it('bấm nút phát select với id danh mục', async () => {
    const w = mount(CategoryBar, { props })
    await w.findAll('button')[1]!.trigger('click')
    expect(w.emitted('select')).toEqual([[2]])
  })
})
