// Kiểm chứng N-05 end-to-end: Echo + pusher-js thật, kênh private qua POST /broadcasting/auth.
// Chạy: node echo-private-check.mjs login   (đã đăng nhập)  |  node echo-private-check.mjs guest  (chưa đăng nhập)
// Cùng logic với channelAuthorizer trong app/fe/src/lib/echo.ts (fetch + cookie + X-XSRF-TOKEN).
const FE = new URL('../../../../app/fe/node_modules/', import.meta.url).pathname
const Echo = (await import(`${FE}laravel-echo/dist/echo.js`)).default
const Pusher = (await import(`${FE}pusher-js/dist/node/pusher.js`)).default

const API = 'http://localhost:8000'
const mode = process.argv[2] ?? 'login'
let cookies = {}

function absorb(res) {
  for (const c of res.headers.getSetCookie()) {
    const [pair] = c.split(';')
    const i = pair.indexOf('=')
    cookies[pair.slice(0, i)] = pair.slice(i + 1)
  }
}
const cookieHeader = () => Object.entries(cookies).map(([k, v]) => `${k}=${v}`).join('; ')
const xsrf = () => (cookies['XSRF-TOKEN'] ? decodeURIComponent(cookies['XSRF-TOKEN']) : null)

absorb(await fetch(`${API}/auth/csrf`))
if (mode === 'login') {
  const res = await fetch(`${API}/auth/login`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', Accept: 'application/json', Cookie: cookieHeader(), 'X-XSRF-TOKEN': xsrf() },
    body: JSON.stringify({ email: 'spike@sora.test', password: 'secret-pass' }),
  })
  absorb(res)
  console.log('LOGIN', res.status)
}

const authorizer = async (params, callback) => {
  const res = await fetch(`${API}/broadcasting/auth`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', Accept: 'application/json', Cookie: cookieHeader(), ...(xsrf() ? { 'X-XSRF-TOKEN': xsrf() } : {}) },
    body: JSON.stringify({ socket_id: params.socketId, channel_name: params.channelName }),
  })
  console.log('AUTH', params.channelName, res.status)
  if (!res.ok) return callback(new Error(`HTTP ${res.status}`), null)
  callback(null, await res.json())
}

globalThis.window = globalThis
globalThis.Pusher = Pusher
const echo = new Echo({
  broadcaster: 'reverb', key: 'sora-key', wsHost: '127.0.0.1', wsPort: 8080, wssPort: 443,
  forceTLS: false, enabledTransports: ['ws'],
  channelAuthorization: { transport: 'ajax', endpoint: `${API}/broadcasting/auth`, customHandler: authorizer },
})

let received = null
const state = { 'spike.private': 'pending', 'spike.denied': 'pending' }
for (const name of Object.keys(state)) {
  const ch = echo.private(name)
  ch.subscribed(() => { state[name] = 'allowed'; console.log('STATE', name, 'allowed') })
  ch.error(() => { state[name] = 'denied'; console.log('STATE', name, 'denied') })
  if (name === 'spike.private') ch.listen('.BroadcastSpikePrivate', (p) => { received = Date.now(); console.log('RECV BroadcastSpikePrivate', JSON.stringify(p)) })
}

setTimeout(async () => {
  const start = Date.now()
  await fetch(`${API}/api/realtime/spike/private`, { method: 'POST' })
  setTimeout(() => {
    console.log('RESULT', JSON.stringify(state), 'received=', received !== null, received ? `after_ms=${received - start}` : '')
    echo.disconnect()
    process.exit(0)
  }, 1500)
}, 2000)
