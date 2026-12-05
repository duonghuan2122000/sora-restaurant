// Gọi API backend (Laravel for Rust). Địa chỉ lấy từ VITE_API_URL.
// Xác thực bằng cookie session (N-01): luôn gửi cookie và chép cookie XSRF-TOKEN sang header X-XSRF-TOKEN.
const baseUrl = (import.meta.env.VITE_API_URL ?? 'http://localhost:8000').replace(/\/$/, '')

export class ApiError extends Error {
  constructor(
    public status: number,
    message: string,
  ) {
    super(message)
  }
}

export function readXsrfToken(cookies: string = document.cookie): string | null {
  const match = cookies.split('; ').find((part) => part.startsWith('XSRF-TOKEN='))
  return match ? decodeURIComponent(match.slice('XSRF-TOKEN='.length)) : null
}

async function request<T>(url: string, init: RequestInit = {}): Promise<T> {
  const xsrf = readXsrfToken()
  const response = await fetch(url, {
    ...init,
    credentials: 'include',
    headers: {
      Accept: 'application/json',
      'Content-Type': 'application/json',
      ...(xsrf ? { 'X-XSRF-TOKEN': xsrf } : {}),
      ...init.headers,
    },
  })
  if (!response.ok) throw new ApiError(response.status, response.statusText)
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
