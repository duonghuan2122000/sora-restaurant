import Echo from 'laravel-echo'
import Pusher from 'pusher-js'
global.WebSocket = (await import('ws')).default
global.window = global
global.window.Pusher = Pusher
globalThis.Pusher = Pusher

const echo = new Echo({
  broadcaster: 'reverb',
  key: 'sora-key',
  wsHost: '127.0.0.1',
  wsPort: 8080,
  wssPort: 443,
  forceTLS: false,
  enabledTransports: ['ws'],
  authEndpoint: 'http://localhost:8000/broadcasting/auth',
})

echo.connector.pusher.connection.bind('connected', () => console.log('CONNECTED'))
echo.connector.pusher.connection.bind('error', (e) => console.log('ERROR', JSON.stringify(e)))
echo.connector.pusher.connection.bind('unavailable', () => {
  console.log('UNAVAILABLE')
  process.exit(0)
})
echo.connector.pusher.connection.bind('failed', () => {
  console.log('FAILED')
  process.exit(0)
})
echo.connector.pusher.connection.bind('state_change', (s) => console.log('STATE', JSON.stringify(s)))

setTimeout(() => {
  console.log('TIMEOUT_NO_ERROR_EVENT')
  process.exit(1)
}, 15000)
