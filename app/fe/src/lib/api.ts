// Gọi API backend (Laravel for Rust). Địa chỉ lấy từ VITE_API_URL.
// Xác thực bằng cookie session (N-01): luôn gửi cookie và chép cookie XSRF-TOKEN sang header X-XSRF-TOKEN.
const baseUrl = (import.meta.env.VITE_API_URL ?? 'http://localhost:8000').replace(/\/$/, '')

/** Lỗi theo trường: tên trường (lồng nhau dùng dấu chấm) → danh sách thông báo. */
export type FieldErrors = Record<string, string[]>

/** Lỗi API theo quy ước N-12: `{ code, message, errors? }`. */
export class ApiError extends Error {
  public code: string
  public errors: FieldErrors

  constructor(
    public status: number,
    message: string,
    extra: { code?: string; errors?: FieldErrors } = {},
  ) {
    super(message)
    this.code = extra.code ?? 'unknown_error'
    this.errors = extra.errors ?? {}
  }
}

/** Thông báo tiếng Việt chung khi phản hồi lỗi không theo quy ước (không dùng statusText tiếng Anh). */
export function fallbackMessage(status: number): string {
  if (status === 0) return 'Không kết nối được tới máy chủ, vui lòng kiểm tra mạng và thử lại.'
  if (status === 401) return 'Bạn chưa đăng nhập.'
  if (status === 403) return 'Bạn không có quyền thực hiện thao tác này.'
  if (status === 404) return 'Không tìm thấy.'
  if (status === 405) return 'Phương thức không được hỗ trợ.'
  if (status === 409) return 'Thao tác xung đột với trạng thái hiện tại.'
  if (status === 422) return 'Dữ liệu không hợp lệ.'
  if (status === 429) return 'Bạn thao tác quá nhanh, vui lòng thử lại sau.'
  if (status >= 500) return 'Hệ thống đang gặp sự cố, vui lòng thử lại sau.'
  return 'Đã có lỗi xảy ra, vui lòng thử lại.'
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

/** Đọc phản hồi lỗi thành ApiError; mọi dạng sai quy ước đều quy về thông báo chung. */
export async function parseApiError(response: Response): Promise<ApiError> {
  let body: unknown = null
  try {
    body = await response.json()
  } catch {
    body = null
  }
  const data = isRecord(body) ? body : {}
  const errors: FieldErrors = {}
  if (isRecord(data.errors)) {
    for (const [field, messages] of Object.entries(data.errors)) {
      if (Array.isArray(messages)) {
        const list = messages.filter((m): m is string => typeof m === 'string')
        if (list.length > 0) errors[field] = list
      }
    }
  }
  return new ApiError(
    response.status,
    typeof data.message === 'string' && data.message !== ''
      ? data.message
      : fallbackMessage(response.status),
    { code: typeof data.code === 'string' ? data.code : undefined, errors },
  )
}

export function readXsrfToken(cookies: string = document.cookie): string | null {
  const match = cookies.split('; ').find((part) => part.startsWith('XSRF-TOKEN='))
  return match ? decodeURIComponent(match.slice('XSRF-TOKEN='.length)) : null
}

let unauthorizedHandler: (() => void) | null = null

/** Đăng ký hàm chạy khi máy chủ trả 401 ở một yêu cầu thường (trừ các đường dẫn `/auth/*`). */
export function setUnauthorizedHandler(handler: (() => void) | null) {
  unauthorizedHandler = handler
}

async function request<T>(url: string, init: RequestInit = {}): Promise<T> {
  const xsrf = readXsrfToken()
  let response: Response
  try {
    response = await fetch(url, {
      ...init,
      credentials: 'include',
      headers: {
        Accept: 'application/json',
        'Content-Type': 'application/json',
        ...(xsrf ? { 'X-XSRF-TOKEN': xsrf } : {}),
        ...init.headers,
      },
    })
  } catch {
    throw new ApiError(0, fallbackMessage(0), { code: 'network_error' })
  }
  if (!response.ok) {
    if (response.status === 401 && !new URL(url, 'http://x').pathname.startsWith('/auth/')) {
      unauthorizedHandler?.()
    }
    throw await parseApiError(response)
  }
  return response.status === 204 ? (undefined as T) : ((await response.json()) as T)
}

/** Route nhóm `api` (tiền tố /api). */
export function api<T>(path: string, init: RequestInit = {}): Promise<T> {
  return request<T>(`${baseUrl}/api${path}`, init)
}

/** Route nhóm `web` có session + CSRF (đăng nhập, đăng xuất, /broadcasting/auth). */
export function web<T>(path: string, init: RequestInit = {}): Promise<T> {
  return request<T>(`${baseUrl}${path}`, init)
}
