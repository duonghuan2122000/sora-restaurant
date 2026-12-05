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

let gotQueued = false
let gotImmediate = false

echo.connector.pusher.connection.bind('connected', () => console.log('CONNECTED'))
echo.connector.pusher.connection.bind('error', (e) => console.log('ERROR', JSON.stringify(e)))
echo.connector.pusher.connection.bind('unavailable', () => console.log('UNAVAILABLE'))
echo.connector.pusher.connection.bind('failed', () => console.log('FAILED'))

echo
  .channel('spike.reverb')
  .listen('.BroadcastSpikeQueued', (p) => {
    gotQueued = true
    console.log('RECV BroadcastSpikeQueued', p)
  })
  .listen('.BroadcastSpikeImmediate', (p) => {
    gotImmediate = true
    console.log('RECV BroadcastSpikeImmediate', p)
  })

setTimeout(async () => {
  const start = Date.now()
  await fetch('http://127.0.0.1:8000/api/realtime/spike/queued', { method: 'POST' })
  await fetch('http://127.0.0.1:8000/api/realtime/spike/immediate', { method: 'POST' })
  setTimeout(() => {
    console.log('elapsed_ms', Date.now() - start, 'queued=', gotQueued, 'immediate=', gotImmediate)
    echo.leaveChannel('spike.reverb')
    echo.disconnect()
    process.exit(gotQueued && gotImmediate ? 0 : 1)
  }, 2000)
}, 1500)
