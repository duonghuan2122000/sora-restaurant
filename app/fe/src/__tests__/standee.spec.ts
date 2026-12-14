import { describe, expect, it } from 'vitest'
import { buildStandeeHtml } from '@/lib/standee'

describe('standee A6', () => {
  it('mỗi bàn một trang, có @page A6 và escape tên', async () => {
    const html = await buildStandeeHtml({ brandName: 'Sora', logoUrl: '', branchName: 'Q1' }, [
      { tableName: 'B01', url: 'https://a.vn/m/q1/t1' },
      { tableName: '<b>', url: 'https://a.vn/m/q1/t2' },
    ])
    expect(html).toContain('size:A6')
    expect(html.match(/<section>/g)).toHaveLength(2)
    expect(html).toContain('&#60;b&#62;')
    expect(html).toContain('<svg')
  })
})
