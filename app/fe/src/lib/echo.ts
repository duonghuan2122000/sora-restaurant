// Kết nối WebSocket tới Laravel Reverb qua Laravel Echo. Gọi createEcho() khi cần nghe kênh.
// Kênh private xin quyền ở POST /broadcasting/auth bằng cookie session + CSRF (N-01, N-05).
import Echo from 'laravel-echo'
import Pusher from 'pusher-js'
import type { ChannelAuthorizationHandler } from 'pusher-js'
import { readXsrfToken } from './api'

const apiUrl = () => (import.meta.env.VITE_API_URL ?? 'http://localhost:8000').replace(/\/$/, '')

/**
 * Xin quyền nghe kênh private. Dùng fetch (không dùng XHR mặc định của pusher-js) để gửi cookie session
 * chéo cổng và gắn X-XSRF-TOKEN đọc lúc gọi (token có thể đổi sau khi đăng nhập).
 */
export const channelAuthorizer: ChannelAuthorizationHandler = (params, callback) => {
  const xsrf = readXsrfToken()
  fetch(`${apiUrl()}/broadcasting/auth`, {
    method: 'POST',
    credentials: 'include',
    headers: {
      Accept: 'application/json',
      'Content-Type': 'application/json',
      ...(xsrf ? { 'X-XSRF-TOKEN': xsrf } : {}),
    },
    body: JSON.stringify({ socket_id: params.socketId, channel_name: params.channelName }),
  })
    .then(async (response) => {
      if (!response.ok) {
        callback(new Error(`Bị từ chối (HTTP ${response.status})`), null)
        return
      }
      callback(null, await response.json())
    })
    .catch((error: unknown) =>
      callback(error instanceof Error ? error : new Error(String(error)), null),
    )
}

export function createEcho() {
  ;(window as unknown as { Pusher: typeof Pusher }).Pusher = Pusher
  const scheme = import.meta.env.VITE_REVERB_SCHEME ?? 'http'
  return new Echo({
    broadcaster: 'reverb',
    key: import.meta.env.VITE_REVERB_APP_KEY,
    wsHost: import.meta.env.VITE_REVERB_HOST ?? 'localhost',
    wsPort: Number(import.meta.env.VITE_REVERB_PORT ?? 8080),
    wssPort: Number(import.meta.env.VITE_REVERB_PORT ?? 443),
    forceTLS: scheme === 'https',
    enabledTransports: ['ws', 'wss'],
    authEndpoint: `${apiUrl()}/broadcasting/auth`,
    channelAuthorization: {
      transport: 'ajax',
      endpoint: `${apiUrl()}/broadcasting/auth`,
      customHandler: channelAuthorizer,
    },
  })
}
