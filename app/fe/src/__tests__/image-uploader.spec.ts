import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import ImageUploader from '@/components/ImageUploader.vue'
import { ApiError } from '@/lib/api'
import * as lib from '@/lib/imageUpload'

vi.mock('@/lib/imageUpload', async (orig) => {
  const actual = await orig<typeof import('@/lib/imageUpload')>()
  return { ...actual, uploadImage: vi.fn<typeof actual.uploadImage>() }
})

const uploadMock = vi.mocked(lib.uploadImage)
const png = new File(['abc'], 'a.png', { type: 'image/png' })
const gif = new File(['abc'], 'a.gif', { type: 'image/gif' })

const image: lib.UploadedImage = {
  path: 'uploads/logo/x.png',
  url: 'http://cdn/x.png',
  contentType: 'image/png',
  size: 3,
  purpose: 'logo',
}

function mountIt(props: Record<string, unknown> = {}) {
  return mount(ImageUploader, { props: { purpose: 'logo', ...props } })
}

async function choose(w: ReturnType<typeof mountIt>, file: File) {
  const input = w.find('input[type=file]')
  Object.defineProperty(input.element, 'files', { value: [file], configurable: true })
  await input.trigger('change')
  await flushPromises()
}

describe('ImageUploader', () => {
  beforeEach(() => {
    uploadMock.mockReset()
    URL.createObjectURL = vi.fn<(o: Blob) => string>(() => 'blob:preview')
    URL.revokeObjectURL = vi.fn<(u: string) => void>()
  })

  it('chọn ảnh hợp lệ: xem trước, tiến độ, rồi phát sự kiện', async () => {
    let report: (p: number) => void = () => {}
    let finish: (i: lib.UploadedImage) => void = () => {}
    uploadMock.mockImplementation(
      (_f, _p, o) =>
        new Promise((res) => {
          report = o!.onProgress!
          finish = res
        }),
    )
    const w = mountIt()
    await choose(w, png)
    expect(w.find('img').attributes('src')).toBe('blob:preview')
    report(40)
    await flushPromises()
    expect(w.find('[role=progressbar]').attributes('aria-valuenow')).toBe('40')
    finish(image)
    await flushPromises()
    expect(w.emitted('update:modelValue')![0]).toEqual([image.url])
    expect(w.emitted('uploaded')![0]).toEqual([image])
    expect(w.find('[role=progressbar]').exists()).toBe(false)
    expect(w.text()).toContain('Đã tải ảnh xong')
  })

  it('file sai loại: báo lỗi và không gọi tải lên', async () => {
    const w = mountIt()
    await choose(w, gif)
    expect(uploadMock).not.toHaveBeenCalled()
    expect(w.text()).toContain('JPG, PNG hoặc WebP')
  })

  it('file quá 5 MB: báo lỗi', async () => {
    const big = new File(['x'], 'b.png', { type: 'image/png' })
    Object.defineProperty(big, 'size', { value: 6_000_000 })
    const w = mountIt()
    await choose(w, big)
    expect(uploadMock).not.toHaveBeenCalled()
    expect(w.text()).toContain('5 MB')
  })

  it('lỗi máy chủ: hiện lỗi theo trường và thử lại được', async () => {
    uploadMock.mockRejectedValueOnce(
      new ApiError(422, 'Sai', { errors: { key: ['Ảnh không hợp lệ'] } }),
    )
    const w = mountIt()
    await choose(w, png)
    expect(w.text()).toContain('Ảnh không hợp lệ')
    uploadMock.mockResolvedValueOnce(image)
    await w.findAll('button').find((b) => b.text() === 'Thử lại')!.trigger('click')
    await flushPromises()
    expect(uploadMock).toHaveBeenCalledTimes(2)
    expect(w.emitted('uploaded')).toHaveLength(1)
  })

  it('xóa ảnh phát null', async () => {
    const w = mountIt({ modelValue: 'http://cdn/old.png' })
    expect(w.find('img').attributes('src')).toBe('http://cdn/old.png')
    await w.findAll('button').find((b) => b.text() === 'Xóa ảnh')!.trigger('click')
    expect(w.emitted('update:modelValue')![0]).toEqual([null])
  })

  it('hủy khi đang tải', async () => {
    let signal: AbortSignal | undefined
    uploadMock.mockImplementation((_f, _p, o) => {
      signal = o!.signal
      return new Promise(() => {})
    })
    const w = mountIt()
    await choose(w, png)
    await w.findAll('button').find((b) => b.text() === 'Hủy')!.trigger('click')
    expect(signal!.aborted).toBe(true)
    expect(w.emitted('update:modelValue')![0]).toEqual([null])
  })

  it('chọn ảnh mới khi đang tải hủy lần cũ', async () => {
    const signals: AbortSignal[] = []
    uploadMock.mockImplementation((_f, _p, o) => {
      signals.push(o!.signal!)
      return new Promise(() => {})
    })
    const w = mountIt()
    await choose(w, png)
    await choose(w, png)
    expect(signals[0]!.aborted).toBe(true)
    expect(signals[1]!.aborted).toBe(false)
  })

  it('disabled: không chọn được', async () => {
    const w = mountIt({ disabled: true })
    await choose(w, png)
    expect(uploadMock).not.toHaveBeenCalled()
    expect(w.find('input[type=file]').attributes('disabled')).toBeDefined()
  })

  it('kéo thả chỉ lấy file đầu tiên', async () => {
    uploadMock.mockResolvedValue(image)
    const w = mountIt()
    await w.find('.sora-image-uploader__frame').trigger('drop', {
      dataTransfer: { files: [png, gif] },
    })
    await flushPromises()
    expect(uploadMock).toHaveBeenCalledTimes(1)
    expect(uploadMock.mock.calls[0]![0]).toBe(png)
  })

  it('áp modifier theo mục đích', () => {
    for (const p of ['logo', 'cover', 'item'] as const) {
      expect(mountIt({ purpose: p }).classes()).toContain(`sora-image-uploader--${p}`)
    }
  })

  it('bàn phím Enter mở hộp chọn file', async () => {
    const w = mountIt()
    const click = vi.spyOn(w.find('input[type=file]').element as HTMLInputElement, 'click')
    await w.find('.sora-image-uploader__frame').trigger('keydown.enter')
    expect(click).toHaveBeenCalled()
  })
})
