import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import MenuHeader from '@/components/customer/MenuHeader.vue'
import { fakeMenuHeader } from '@/lib/customerMenu'

describe('MenuHeader (F-05)', () => {
  it('hiện chi nhánh, bàn, giờ mở cửa và thông báo', () => {
    const t = mount(MenuHeader, { props: { header: fakeMenuHeader } }).text()
    expect(t).toContain('Sora Quận 1')
    expect(t).toContain('Bàn 12')
    expect(t).toContain('10:00 – 22:00')
    expect(t).toContain('Wi-Fi')
  })

  it('ngoài giờ: báo giờ mở lại, ẩn thông báo khi null, logo ảnh khi có', () => {
    const w = mount(MenuHeader, {
      props: {
        header: {
          ...fakeMenuHeader,
          open: false,
          next_open_text: 'Mở lại 10:00',
          notice: null,
          brand: { name: 'Sora', logo_url: '/l.png' },
        },
      },
    })
    expect(w.text()).toContain('ngoài giờ mở cửa')
    expect(w.text()).toContain('Mở lại 10:00')
    expect(w.find('[role=note]').exists()).toBe(false)
    expect(w.find('img').attributes('src')).toBe('/l.png')
  })
})
