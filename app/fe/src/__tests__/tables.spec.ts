import { describe, expect, it } from 'vitest'
import { BULK_MAX, buildTableNames, validateBulkTables, type BulkInput } from '@/lib/tables'

const ok: BulkInput = { prefix: 'B', from: '1', to: '20', areaId: 3 }

describe('buildTableNames', () => {
  it('sinh B01…B20 với đệm 2 chữ số', () => {
    const names = buildTableNames('B', 1, 20)
    expect(names).toHaveLength(20)
    expect(names[0]).toBe('B01')
    expect(names[19]).toBe('B20')
  })

  it('số lớn hơn 99 không đệm thêm', () => {
    expect(buildTableNames('T', 99, 100)).toEqual(['T99', 'T100'])
  })

  it('cắt khoảng trắng tiền tố', () => {
    expect(buildTableNames('  B ', 5, 5)).toEqual(['B05'])
  })
})

describe('validateBulkTables', () => {
  it('dãy hợp lệ → không lỗi', () => {
    expect(validateBulkTables(ok)).toEqual({})
  })

  it('tiền tố rỗng → lỗi prefix', () => {
    expect(validateBulkTables({ ...ok, prefix: '  ' }).prefix).toBeDefined()
  })

  it('dãy ngược → lỗi to', () => {
    expect(validateBulkTables({ ...ok, from: '10', to: '2' }).to).toBeDefined()
  })

  it('không phải số nguyên → lỗi from', () => {
    expect(validateBulkTables({ ...ok, from: 'x' }).from).toBeDefined()
  })

  it(`vượt ${BULK_MAX} bàn → lỗi to`, () => {
    expect(validateBulkTables({ ...ok, from: '1', to: String(BULK_MAX + 1) }).to).toBeDefined()
    expect(validateBulkTables({ ...ok, from: '1', to: String(BULK_MAX) })).toEqual({})
  })

  it('chưa chọn khu vực → lỗi area_id', () => {
    expect(validateBulkTables({ ...ok, areaId: null }).area_id).toBeDefined()
  })
})
