import { beforeEach, describe, expect, it, vi } from 'vitest'
import { markBatchReady, markItemReady, undoReady } from '@/lib/kdsCards'

const { web } = vi.hoisted(() => ({
  web: vi.fn<(path: string, init?: RequestInit) => Promise<unknown>>(),
}))
vi.mock('@/lib/api', () => ({ web }))

describe('lib/kdsCards — gọi API K-03', () => {
  beforeEach(() => web.mockReset())

  it('bếp không gửi station; owner/manager gửi ?station=', async () => {
    web.mockResolvedValue({ ids: [1], status: 'ready' })
    await markItemReady(2, 5)
    expect(web).toHaveBeenLastCalledWith('/branches/2/kitchen/items/5/ready', { method: 'POST' })
    await markBatchReady(2, 7, 'bar')
    expect(web).toHaveBeenLastCalledWith('/branches/2/kitchen/batches/7/ready?station=bar', {
      method: 'POST',
    })
  })

  it('undo gửi ids trong body', async () => {
    web.mockResolvedValue({ ids: [1, 2], status: 'cooking' })
    await undoReady(2, [1, 2], 'kitchen')
    expect(web).toHaveBeenLastCalledWith('/branches/2/kitchen/items/undo?station=kitchen', {
      method: 'POST',
      body: JSON.stringify({ ids: [1, 2] }),
    })
  })
})
