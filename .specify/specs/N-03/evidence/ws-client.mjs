// Client kiểm thử N-03: nối Reverb (giao thức Pusher), đăng ký kênh thử, in mọi sự kiện nhận được kèm thời điểm.
const url = process.env.REVERB_URL ?? 'ws://127.0.0.1:8080/app/sora-key?protocol=7&client=spike&version=1';
const seconds = Number(process.env.LISTEN_SECONDS ?? 20);
const ws = new WebSocket(url);
ws.onopen = () => {
  console.log(`${new Date().toISOString()} OPEN`);
  ws.send(JSON.stringify({ event: 'pusher:subscribe', data: { channel: 'spike.reverb' } }));
};
ws.onmessage = (e) => {
  console.log(`${new Date().toISOString()} RECV ${e.data}`);
};
ws.onerror = (e) => console.log(`${new Date().toISOString()} ERROR ${e.message ?? e.type}`);
ws.onclose = (e) => console.log(`${new Date().toISOString()} CLOSE ${e.code}`);
setTimeout(() => { ws.close(); }, seconds * 1000);
