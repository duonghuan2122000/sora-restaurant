// Kết nối WebSocket tới Laravel Reverb qua Laravel Echo. Chưa dùng ở đâu; gọi createEcho() khi cần nghe kênh.
import Echo from 'laravel-echo'
import Pusher from 'pusher-js'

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
    authEndpoint: `${(import.meta.env.VITE_API_URL ?? 'http://localhost:8000').replace(/\/$/, '')}/broadcasting/auth`,
  })
}
