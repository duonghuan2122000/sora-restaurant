import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import MenuItemList from '@/components/customer/MenuItemList.vue'
import { isOrderable, type MenuItem } from '@/lib/customerMenu'
import { fakeCustomerMenu } from './fixtures/menu'

const base = fakeCustomerMenu.categories[0]!.items[0]!
const breakfast: MenuItem = { ...base, id: 900, name: 'Phở sáng', available_now: false, sale_from: '6:00' }

describe('Ngoài giờ mở cửa / khung giờ món (F-13)', () => {
  it('isOrderable theo BR-07/BR-08', () => {
    expect(isOrderable(base)).toBe(true)
    expect(isOrderable(base, false)).toBe(false)
    expect(isOrderable(breakfast)).toBe(false)
    expect(isOrderable({ ...base, sold_out: true })).toBe(false)
  })

  it('ngoài khung giờ: hiện "Bán từ 6:00" và không phát select', async () => {
    const w = mount(MenuItemList, { props: { items: [breakfast] } })
    expect(w.find('[data-test="sale-from"]').text()).toBe('Bán từ 6:00')
    await w.find('article').trigger('click')
    expect(w.emitted('select')).toBeUndefined()
  })

  it('chi nhánh đóng cửa: menu chỉ xem, không phát select', async () => {
    const w = mount(MenuItemList, { props: { items: [base], branchOpen: false } })
    await w.find('article').trigger('click')
    expect(w.emitted('select')).toBeUndefined()
  })

  it('đang mở và trong giờ: chọn được', async () => {
    const w = mount(MenuItemList, { props: { items: [base] } })
    await w.find('article').trigger('click')
    expect(w.emitted('select')).toHaveLength(1)
  })
})
