// Tải ảnh lên theo hợp đồng N-21: xin đường dẫn tạm (presign) → PUT lên kho → xác nhận (confirm).
import { ApiError, fallbackMessage, web } from '@/lib/api'

export type UploadPurpose = 'logo' | 'cover' | 'item'

export const ALLOWED_IMAGE_TYPES = ['image/jpeg', 'image/png', 'image/webp'] as const
export const MAX_IMAGE_SIZE = 5_242_880

export interface UploadedImage {
  /** Đường dẫn lưu (key) để lưu vào dữ liệu. */
  path: string
  /** Đường dẫn công khai để hiển thị. */
  url: string
  contentType: string
  size: number
  purpose: UploadPurpose
}

interface PresignResponse {
  key: string
  upload: { url: string; method: string; headers?: Record<string, string> }
}

interface ConfirmResponse {
  path: string
  url: string
  content_type: string
  size: number
}

/** Kiểm tra tại máy; trả thông báo tiếng Việt hoặc null nếu hợp lệ. */
export function validateImage(file: { type: string; size: number }): string | null {
  if (!(ALLOWED_IMAGE_TYPES as readonly string[]).includes(file.type)) {
    return 'Chỉ chấp nhận ảnh JPG, PNG hoặc WebP.'
  }
  if (file.size <= 0) return 'File ảnh rỗng.'
  if (file.size > MAX_IMAGE_SIZE) return 'Ảnh không được lớn hơn 5 MB.'
  return null
}

export interface UploadOptions {
  onProgress?: (percent: number) => void
  signal?: AbortSignal
}

/** Lỗi khi người dùng hủy giữa chừng. */
export class UploadAbortedError extends Error {
  constructor() {
    super('Đã hủy tải ảnh.')
  }
}

function putFile(
  target: PresignResponse['upload'],
  file: File,
  { onProgress, signal }: UploadOptions,
): Promise<void> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest()
    xhr.open(target.method || 'PUT', target.url)
    for (const [name, value] of Object.entries(target.headers ?? {})) {
      xhr.setRequestHeader(name, value)
    }
    xhr.upload.onprogress = (event) => {
      if (event.lengthComputable && event.total > 0) {
        onProgress?.(Math.min(100, Math.round((event.loaded / event.total) * 100)))
      }
    }
    xhr.onload = () => {
      if (xhr.status >= 200 && xhr.status < 300) {
        onProgress?.(100)
        resolve()
      } else {
        reject(
          new ApiError(xhr.status, 'Tải ảnh lên kho lưu trữ thất bại, vui lòng thử lại.', {
            code: 'upload_failed',
          }),
        )
      }
    }
    xhr.onerror = () =>
      reject(new ApiError(0, fallbackMessage(0), { code: 'network_error' }))
    xhr.onabort = () => reject(new UploadAbortedError())
    signal?.addEventListener('abort', () => xhr.abort(), { once: true })
    xhr.send(file)
  })
}

/** Thực hiện trọn luồng tải ảnh. Ném `ApiError`, hoặc `UploadAbortedError` khi bị hủy. */
export async function uploadImage(
  file: File,
  purpose: UploadPurpose,
  options: UploadOptions = {},
): Promise<UploadedImage> {
  if (options.signal?.aborted) throw new UploadAbortedError()
  const presign = await web<PresignResponse>('/uploads/presign', {
    method: 'POST',
    body: JSON.stringify({ purpose, content_type: file.type, size: file.size }),
  })
  if (options.signal?.aborted) throw new UploadAbortedError()
  await putFile(presign.upload, file, options)
  if (options.signal?.aborted) throw new UploadAbortedError()
  const done = await web<ConfirmResponse>('/uploads/confirm', {
    method: 'POST',
    body: JSON.stringify({ key: presign.key }),
  })
  return {
    path: done.path,
    url: done.url,
    contentType: done.content_type,
    size: done.size,
    purpose,
  }
}
