import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { channelAuthorizer } from '@/lib/echo'

const params = { socketId: '1.2', channelName: 'private-spike.private' }

describe('channelAuthorizer', () => {
  beforeEach(() => {
    document.cookie = 'XSRF-TOKEN=tok%3D'
  })
  afterEach(() => vi.unstubAllGlobals())

  it('gửi cookie, X-XSRF-TOKEN và trả dữ liệu ký khi được phép', async () => {
    const fetchMock = vi
      .fn<typeof fetch>()
      .mockResolvedValue(new Response(JSON.stringify({ auth: 'key:sig' }), { status: 200 }))
    vi.stubGlobal('fetch', fetchMock)
    const result = await new Promise<[Error | null, unknown]>((resolve) =>
      channelAuthorizer(params, (error, data) => resolve([error, data])),
    )
    const [url, init] = fetchMock.mock.calls[0]!
    expect(String(url)).toMatch(/\/broadcasting\/auth$/)
    expect(init!.credentials).toBe('include')
    expect((init!.headers as Record<string, string>)['X-XSRF-TOKEN']).toBe('tok=')
    expect(JSON.parse(init!.body as string)).toEqual({
      socket_id: '1.2',
      channel_name: 'private-spike.private',
    })
    expect(result).toEqual([null, { auth: 'key:sig' }])
  })

  it('báo lỗi khi bị từ chối (403)', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn<typeof fetch>().mockResolvedValue(new Response('{}', { status: 403 })),
    )
    const [error, data] = await new Promise<[Error | null, unknown]>((resolve) =>
      channelAuthorizer(params, (e, d) => resolve([e, d])),
    )
    expect(error?.message).toContain('403')
    expect(data).toBeNull()
  })
})
