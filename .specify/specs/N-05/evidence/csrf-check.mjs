// Đã đăng nhập nhưng gửi /broadcasting/auth thiếu / có X-XSRF-TOKEN.
const API = 'http://localhost:8000'
const cookies = {}
const absorb = (res) => {
  for (const c of res.headers.getSetCookie()) {
    const [pair] = c.split(';')
    const i = pair.indexOf('=')
    cookies[pair.slice(0, i)] = pair.slice(i + 1)
  }
}
const cookie = () => Object.entries(cookies).map(([k, v]) => `${k}=${v}`).join('; ')
const xsrf = () => decodeURIComponent(cookies['XSRF-TOKEN'])
const body = JSON.stringify({ socket_id: '1.2', channel_name: 'private-spike.private' })

absorb(await fetch(`${API}/auth/csrf`))
const login = await fetch(`${API}/auth/login`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json', Cookie: cookie(), 'X-XSRF-TOKEN': xsrf() },
  body: JSON.stringify({ email: 'spike@sora.test', password: 'secret-pass' }),
})
absorb(login)
console.log('login', login.status)
const noToken = await fetch(`${API}/broadcasting/auth`, { method: 'POST', headers: { 'Content-Type': 'application/json', Cookie: cookie() }, body })
console.log('thiếu X-XSRF-TOKEN ->', noToken.status)
const withToken = await fetch(`${API}/broadcasting/auth`, { method: 'POST', headers: { 'Content-Type': 'application/json', Cookie: cookie(), 'X-XSRF-TOKEN': xsrf() }, body })
console.log('có X-XSRF-TOKEN   ->', withToken.status)
