import { describe, expect, it } from 'vitest'
import { buildMenuItemQuery, formatItemStatus, formatStation } from '@/lib/menuItems'

describe('buildMenuItemQuery', () => {
  it('bỏ qua mọi bộ lọc trống', () => {
    expect(buildMenuItemQuery({})).toBe('')
    expect(buildMenuItemQuery({ category_id: null, status: null, q: '   ' })).toBe('')
  })

  it('ghép đủ bộ lọc và cắt khoảng trắng của q', () => {
    expect(buildMenuItemQuery({ category_id: 3, status: 'sold_out', q: '  phở ' })).toBe(
      '?category_id=3&status=sold_out&q=ph%E1%BB%9F',
    )
  })

  it('giữ category_id = 0 (không bị coi là trống)', () => {
    expect(buildMenuItemQuery({ category_id: 0 })).toBe('?category_id=0')
  })
})

describe('nhãn tiếng Việt', () => {
  it('trạng thái và trạm', () => {
    expect(formatItemStatus('on_sale')).toBe('Đang bán')
    expect(formatItemStatus('sold_out')).toBe('Tạm hết')
    expect(formatItemStatus('hidden')).toBe('Ẩn')
    expect(formatStation('kitchen')).toBe('Bếp')
    expect(formatStation('bar')).toBe('Bar')
    expect(formatStation('counter')).toBe('Quầy')
  })
})
