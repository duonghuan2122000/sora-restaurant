# Khởi động nhanh N-04: Echo trên Vue nhận sự kiện thử

Dựng lại đường đi: backend N-03 (Reverb + queue worker + API) phát sự kiện → trang Vue `/spike/echo` nhận và hiển thị.

## Điều kiện

- Đã làm theo `quickstart.md` của N-03: MySQL chạy, `app/be/.env` có `DB_CONNECTION=mysql`, `QUEUE_CONNECTION=database`, `BROADCAST_CONNECTION=reverb`, `REVERB_APP_ID`/`REVERB_APP_KEY`/`REVERB_APP_SECRET` có giá trị.
- `app/fe/.env` có `VITE_REVERB_APP_KEY` **khớp** với `REVERB_APP_KEY` ở backend, `VITE_REVERB_HOST=localhost`, `VITE_REVERB_PORT=8080`, `VITE_REVERB_SCHEME=http`, `VITE_API_URL=http://localhost:8000` (copy từ `app/fe/.env.example`, không cần sửa nếu chạy local mặc định).

## Các bước (mỗi lệnh một terminal)

1. Backend — theo đúng quickstart N-03:
   1. `cd app/be && cargo run -- migrate` (một lần)
   2. `cargo run -- queue:work --sleep=1`
   3. `cargo run -- reverb:start`
   4. `cargo run`
2. Frontend:
   1. `cd app/fe && cp .env.example .env` (nếu chưa có `.env`)
   2. `npm install`
   3. `npm run dev` (mặc định http://localhost:5173)
3. Mở `http://localhost:5173/spike/echo` trên trình duyệt. Trang hiển thị trạng thái "Đang kết nối..." rồi chuyển "Đã kết nối" khi Echo bắt tay thành công với Reverb.
4. Phát sự kiện thử từ terminal khác:
   - qua queue: `curl -X POST http://127.0.0.1:8000/api/realtime/spike/queued`
   - đẩy ngay: `curl -X POST http://127.0.0.1:8000/api/realtime/spike/immediate`
5. Kết quả mong đợi: trang `/spike/echo` thêm một dòng sự kiện mới (tên sự kiện, nội dung `message`, thời điểm nhận) trong vòng 2 giây, không cần tải lại trang.

## Kiểm tra trạng thái lỗi

- Tắt Reverb (`reverb:start`) trước khi mở trang: trang phải hiển thị trạng thái lỗi/chưa kết nối rõ ràng, không treo trắng.
- Rời trang (chuyển route khác) rồi mở lại: không có kết nối WebSocket cũ bị treo (kiểm tra tab Network của DevTools, số kết nối `ws` không tăng dần sau mỗi lần mở/rời).

## Lưu ý

- Route `/spike/echo` là tạm, dùng để kiểm chứng N-04; gỡ cùng với `/spike/auth` trước khi lên production (xem ghi chú tương tự ở N-03/N-01).
- **Tên event khi gọi `.listen()` phải có dấu `.` ở đầu**: `.listen('.BroadcastSpikeQueued', ...)`. Backend laravel-rust phát tên event trần (`BroadcastSpikeQueued`, không có namespace `App\Events\`), nhưng Echo mặc định tự thêm tiền tố namespace kiểu Laravel PHP khi tên event không bắt đầu bằng `.`. Thiếu dấu `.` thì không nhận được sự kiện nào (đã kiểm chứng, xem `evidence/testcase.md`).
