import { describe, expect, it } from 'vitest'
import { foldVietnamese, matchesQuery } from '@/lib/searchText'

describe('tìm món bỏ dấu (F-08)', () => {
  it('bỏ dấu, đ -> d, hạ chữ thường', () => {
    expect(foldVietnamese('  Bún Bò Huế Đặc Biệt ')).toBe('bun bo hue dac biet')
  })

  it('"bun bo" khớp "Bún bò Huế"; có dấu cũng khớp; không khớp món khác', () => {
    expect(matchesQuery('Bún bò Huế', 'bun bo')).toBe(true)
    expect(matchesQuery('Bún bò Huế', 'BÚN BÒ')).toBe(true)
    expect(matchesQuery('Cơm sườn nướng', 'bun bo')).toBe(false)
  })

  it('các từ khớp không cần liền nhau; rỗng khớp tất cả', () => {
    expect(matchesQuery('Gỏi cuốn tôm thịt', 'tom goi')).toBe(true)
    expect(matchesQuery('Chả giò', '   ')).toBe(true)
  })
})
