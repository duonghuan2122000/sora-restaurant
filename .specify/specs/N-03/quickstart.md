# Khởi động nhanh N-03: phát sự kiện thử tới Reverb

Đã kiểm chứng trên MariaDB 10.11, Rust 1.99, laravel-rust 0.1.6 (xem `evidence/testcase.md`).

## Điều kiện

- MySQL đang chạy; `app/be/.env` có `DB_CONNECTION=mysql`, `DATABASE_URL` trỏ DB dev.
- `QUEUE_CONNECTION=database`, `BROADCAST_CONNECTION=reverb`, `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET` đều có giá trị.

## Các bước (mỗi lệnh một terminal)

1. Migration (một lần): `cd app/be && cargo run -- migrate`
2. Queue worker: `cargo run -- queue:work --sleep=1`
3. Reverb: `cargo run -- reverb:start` (lắng nghe `ws://0.0.0.0:8080`)
4. API: `cargo run` (http://127.0.0.1:8000)
5. Client WebSocket thử: `node .specify/specs/N-03/evidence/ws-client.mjs` (cần Node 22)
6. Phát sự kiện thử:
   - qua queue: `curl -X POST http://127.0.0.1:8000/api/realtime/spike/queued`
   - đẩy ngay: `curl -X POST http://127.0.0.1:8000/api/realtime/spike/immediate`

Kết quả mong đợi: client in `RECV BroadcastSpikeQueued` (hoặc `...Immediate`) trong dưới 2 giây.

## Kiểm tra độ bền

- Tắt worker, gọi `/queued`: job nằm trong bảng `jobs`; bật worker lại thì sự kiện được gửi.
- Tắt worker, gọi `/immediate`: client vẫn nhận ngay.

## Lưu ý

- `--sleep=1` là bắt buộc để đạt dưới 2 giây; mặc định là 3 giây.
- Route `/api/realtime/spike/*` là tạm, chưa có xác thực; gỡ trước khi lên production.
