import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ApiError } from '@/lib/api'
import { UploadAbortedError, uploadImage, validateImage } from '@/lib/imageUpload'

describe('validateImage', () => {
  it('chấp nhận JPG/PNG/WebP hợp lệ', () => {
    for (const type of ['image/jpeg', 'image/png', 'image/webp']) {
      expect(validateImage({ type, size: 1000 })).toBeNull()
    }
    expect(validateImage({ type: 'image/png', size: 5_242_880 })).toBeNull()
  })

  it('từ chối sai loại, rỗng, quá 5 MB', () => {
    expect(validateImage({ type: 'image/gif', size: 10 })).toMatch(/JPG, PNG hoặc WebP/)
    expect(validateImage({ type: 'application/pdf', size: 10 })).not.toBeNull()
    expect(validateImage({ type: 'image/png', size: 0 })).toMatch(/rỗng/)
    expect(validateImage({ type: 'image/png', size: 5_242_881 })).toMatch(/5 MB/)
  })
})

class FakeXhr {
  static instances: FakeXhr[] = []
  static status = 200
  upload: { onprogress: ((e: unknown) => void) | null } = { onprogress: null }
  onload: (() => void) | null = null
  onerror: (() => void) | null = null
  onabort: (() => void) | null = null
  status = 0
  headers: Record<string, string> = {}
  method = ''
  url = ''
  body: unknown = null
  constructor() {
    FakeXhr.instances.push(this)
  }
  open(method: string, url: string) {
    this.method = method
    this.url = url
  }
  setRequestHeader(k: string, v: string) {
    this.headers[k] = v
  }
  send(body: unknown) {
    this.body = body
    this.upload.onprogress?.({ lengthComputable: true, loaded: 50, total: 100 })
    queueMicrotask(() => {
      if (FakeXhr.status === 0) return
      this.status = FakeXhr.status
      this.onload?.()
    })
  }
  abort() {
    this.onabort?.()
  }
}

function json(data: unknown, status = 200) {
  return new Response(JSON.stringify(data), { status })
}

const file = new File(['abc'], 'a.png', { type: 'image/png' })

describe('uploadImage', () => {
  beforeEach(() => {
    FakeXhr.instances = []
    FakeXhr.status = 200
    vi.stubGlobal('XMLHttpRequest', FakeXhr)
  })
  afterEach(() => vi.unstubAllGlobals())

  it('presign → PUT → confirm, báo tiến độ và trả kết quả', async () => {
    const fetchMock = vi
      .fn<typeof fetch>()
      .mockResolvedValueOnce(
        json({
          key: 'uploads/logo/x.png',
          upload: { url: 'http://s3/x', method: 'PUT', headers: { 'Content-Type': 'image/png' } },
        }),
      )
      .mockResolvedValueOnce(
        json({ path: 'uploads/logo/x.png', url: 'http://cdn/x.png', content_type: 'image/png', size: 3 }),
      )
    vi.stubGlobal('fetch', fetchMock)
    const progress: number[] = []
    const result = await uploadImage(file, 'logo', { onProgress: (p) => progress.push(p) })

    expect(fetchMock.mock.calls[0]![0]).toContain('/uploads/presign')
    expect(JSON.parse(fetchMock.mock.calls[0]![1]!.body as string)).toEqual({
      purpose: 'logo',
      content_type: 'image/png',
      size: 3,
    })
    expect(FakeXhr.instances[0]!.method).toBe('PUT')
    expect(FakeXhr.instances[0]!.headers['Content-Type']).toBe('image/png')
    expect(fetchMock.mock.calls[1]![0]).toContain('/uploads/confirm')
    expect(progress).toEqual([50, 100])
    expect(result).toMatchObject({ path: 'uploads/logo/x.png', url: 'http://cdn/x.png', purpose: 'logo' })
  })

  it('ném ApiError 422 từ presign và không PUT', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn<typeof fetch>().mockResolvedValue(
        json({ code: 'validation_failed', message: 'Sai', errors: { size: ['Quá lớn'] } }, 422),
      ),
    )
    await expect(uploadImage(file, 'item')).rejects.toMatchObject({ status: 422 })
    expect(FakeXhr.instances).toHaveLength(0)
  })

  it('báo lỗi khi kho từ chối PUT', async () => {
    FakeXhr.status = 403
    vi.stubGlobal(
      'fetch',
      vi
        .fn<typeof fetch>()
        .mockResolvedValueOnce(json({ key: 'k', upload: { url: 'u', method: 'PUT' } })),
    )
    const err = await uploadImage(file, 'cover').catch((e) => e)
    expect(err).toBeInstanceOf(ApiError)
    expect(err.code).toBe('upload_failed')
  })

  it('hủy giữa chừng ném UploadAbortedError', async () => {
    FakeXhr.status = 0
    vi.stubGlobal(
      'fetch',
      vi
        .fn<typeof fetch>()
        .mockResolvedValueOnce(json({ key: 'k', upload: { url: 'u', method: 'PUT' } })),
    )
    const ctrl = new AbortController()
    const p = uploadImage(file, 'logo', { signal: ctrl.signal })
    await vi.waitFor(() => expect(FakeXhr.instances).toHaveLength(1))
    ctrl.abort()
    await expect(p).rejects.toBeInstanceOf(UploadAbortedError)
  })
})
