import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import MenuItemList from '@/components/customer/MenuItemList.vue'
import { fakeCustomerMenu } from '@/lib/customerMenu'

describe('MenuItemCard / MenuItemList (F-07)', () => {
  const items = fakeCustomerMenu.categories.flatMap((c) => c.items)

  it('hiện mỗi món một thẻ với tên và giá', () => {
    const w = mount(MenuItemList, { props: { items } })
    expect(w.findAll('article')).toHaveLength(items.length)
    expect(w.text()).toContain('Bún bò Huế')
    expect(w.text()).toMatch(/59\.000/)
  })

  it('hiện nhãn và "Tạm hết" cho món hết, làm mờ', () => {
    const w = mount(MenuItemList, { props: { items } })
    const out = w.findAll('article').find((a) => a.text().includes('Chả giò'))!
    expect(out.text()).toContain('Tạm hết')
    expect(out.classes()).toContain('sora-menu-card--sold-out')
    expect(w.text()).toContain('Bán chạy')
  })

  it('ảnh lazy-load khi có image_url', () => {
    const w = mount(MenuItemList, { props: { items: [{ ...items[0]!, image_url: '/a.jpg' }] } })
    expect(w.find('img').attributes('loading')).toBe('lazy')
  })
})
