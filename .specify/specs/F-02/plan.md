# Kế hoạch triển khai: F-02 — Quét QR mở hoặc tham gia phiên bàn

**Mã PBI**: F-02
**Liên kết spec**: .specify/specs/F-02/spec.md
**Ngày tạo**: 2026-12-06

## Ngữ cảnh kỹ thuật

- Rust / Laravel for Rust 0.1.6, API JSON thuần (`/api` prefix, nhóm `api` không session — khách không đăng nhập).
- Lưu trữ: MySQL, bảng `tables` (D-03) và `table_sessions` (F-01) đã có; không cần migration mới.
- Giờ mở cửa dùng `services::opening_hours` (B-05) — **không** dùng ở F-02: điều kiện mở/tham gia phiên chỉ phụ thuộc `branches.status`, không phụ thuộc khung giờ (xem "Trường hợp biên" trong spec.md — khóa gọi món ngoài giờ là F-13).
- Không dùng `chrono`/thư viện ngày giờ mới (giống B-05) — response không trả `opened_at` dạng datetime, chỉ trả `token`/`status`/`joined` để tránh phải đọc cột timestamp từ DB.
- Kiểm thử: `cargo test`, feature test gọi `app.post(...)` qua framework test client, DB MySQL thật (`.refresh_database()`), không cần mock.
- Không có constitution riêng; ràng buộc từ `CLAUDE.md` gốc và `app/be/CLAUDE.md`/`AGENTS.md`.

## Kiểm tra theo hiến pháp dự án

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không thanh toán, phiên chỉ open/closed | ✅ | F-02 chỉ tạo/tham gia phiên `open`, không đụng `closed` |
| Không multi-tenant, dữ liệu gắn `branch_id` | ✅ | Chi nhánh suy từ `tables.branch_id` theo token, không nhận branch từ client |
| BR-15: QR luôn theo token, không suy theo vị trí | ✅ | Endpoint chỉ nhận `token`, không nhận mã chi nhánh trên đường dẫn/body |
| Giá tính lại ở server | — | Không áp dụng cho F-02 (không có giá ở bước này) |
| Tiếng Việt cho comment/doc/lỗi | ✅ | |

## Giai đoạn 0 — Kết quả nghiên cứu

Không có điểm `NEEDS CLARIFICATION` kỹ thuật mới — mọi phụ thuộc dữ liệu (bảng `tables`, `table_sessions`, `branches`) đã có từ D-03/F-01/N-08. Quyết định kỹ thuật:

- **Quyết định**: Xác định bàn/chi nhánh chỉ qua `tables.qr_token`; bỏ qua hoàn toàn mọi tham số chi nhánh khác nếu client gửi thêm.
  **Lý do**: BR-15 — tránh suy diễn chi nhánh theo vị trí/đường dẫn, chỉ tin token lưu trong DB.
  **Phương án khác đã xem xét**: Nhận cả `branch_code` trên đường dẫn rồi so khớp — bị loại vì tạo đường vòng để qua được kiểm tra chi nhánh bằng cách đổi `branch_code` trên URL, sai đúng tinh thần BR-15.

- **Quyết định**: Dùng transaction + `SELECT ... FOR UPDATE` trên `table_sessions` (lọc theo `table_id`) trước khi quyết định tạo phiên mới, để tránh tạo hai phiên `open` cùng lúc khi nhiều yêu cầu đến gần như đồng thời (kịch bản chấp nhận 3).
  **Lý do**: `table_sessions` không có ràng buộc unique chặn hai dòng `open` cùng `table_id` (chỉ có index thường); khóa dòng trong transaction là cách rẻ nhất để tránh race mà không cần đổi migration đã merge.
  **Phương án khác đã xem xét**: Thêm unique index có điều kiện (`table_id` khi `status='open'`) — MySQL không hỗ trợ unique index có điều kiện trực tiếp phải dùng cột sinh (generated column), tốn thêm migration ngoài phạm vi 3 giờ của F-02; để lại nếu sau này cần siết chặt hơn.

- **Quyết định**: Mã lỗi riêng cho 3 trường hợp: `invalid_qr_token` (404), `table_inactive` (409), `branch_unavailable` (409, gộp `paused`/`closed`).
  **Lý do**: Khớp FR-008 (3 mã khác nhau) và quy ước lỗi N-12 (`app/be/src/http/error.rs`, `ApiError::abort`).
  **Phương án khác đã xem xét**: Tách `branch_paused`/`branch_closed` thành hai mã — bị loại vì từ góc nhìn khách không cần phân biệt (Giả định trong spec.md), giữ tối giản.

## Giai đoạn 1 — Thiết kế

### Hợp đồng API (`contracts/scan.md`)

`POST /api/customer/scan/{token}` — công khai, không cần đăng nhập.

- Thành công — tạo phiên mới: `201` `{ "branch": {"id","code","name"}, "table": {"id","name"}, "session": {"token","status":"open"}, "joined": false }`
- Thành công — tham gia phiên đang mở: `200`, cùng hình dạng, `"joined": true`
- Lỗi: `404 invalid_qr_token`, `409 table_inactive`, `409 branch_unavailable` (dạng lỗi chuẩn N-12: `{code, message}`)

### Dữ liệu & luồng xử lý

- Module mới `app/be/src/services/table_sessions.rs`: hằng `TOKEN_LEN = 24`, `new_token()` (giống `services::tables::new_token`).
- Handler mới `app/be/src/http/handlers/customer_sessions.rs`, hàm `scan(Params(token))`:
  1. Tìm bàn theo `qr_token` → không có → lỗi `invalid_qr_token`.
  2. Bàn `active = false` → lỗi `table_inactive`.
  3. Tải chi nhánh theo `table.branch_id`; `status != 'active'` → lỗi `branch_unavailable`.
  4. `db::transaction`: `SELECT ... FROM table_sessions WHERE table_id = {id} AND status = 'open' FOR UPDATE`; có → dùng phiên đó (`joined = true`); không có → `INSERT` phiên mới với `new_token()` (thử lại tối đa 3 lần nếu trùng mã, như `tables::store`), `joined = false`.
  5. Trả JSON theo hợp đồng trên.
- Route: thêm `route.post("/customer/scan/{token}", customer_sessions::scan);` trong `app/be/src/routes/api/customer.rs`.

### Kịch bản khởi động nhanh (`quickstart.md`)

1. Tạo bàn qua D-03 (seeder hoặc API), lấy `qr_token`.
2. `POST /api/customer/scan/{qr_token}` → nhận `201`, `session.token`.
3. Gọi lại `POST /api/customer/scan/{qr_token}` lần hai → nhận `200`, `session.token` giống lần đầu, `joined: true`.
4. Đổi `branches.status` sang `paused` → gọi lại → nhận `409 branch_unavailable`.
5. Đổi `tables.active = false` (chi nhánh về `active`) → gọi lại → nhận `409 table_inactive`.
6. Gọi với token ngẫu nhiên không tồn tại → nhận `404 invalid_qr_token`.

## Cấu trúc dự án dự kiến

- Mới: `app/be/src/services/table_sessions.rs`, `app/be/src/http/handlers/customer_sessions.rs`, `app/be/tests/customer_scan.rs`
- Sửa: `app/be/src/services/mod.rs`, `app/be/src/http/handlers/mod.rs`, `app/be/src/routes/api/customer.rs`
- Tài liệu: `.specify/specs/F-02/contracts/scan.md`, `quickstart.md`; `docs/nghiep-vu.md` không cần đổi (mục 3.1 đã khớp); `.specify/specs/F-02/wiki-note.md` (chế độ `--batch`, không sửa `wiki/` trực tiếp)

## Rủi ro & ngoại lệ có lý do

- Race condition tạo trùng phiên: giảm thiểu bằng `FOR UPDATE` trong transaction (xem Giai đoạn 0); không loại trừ 100% tuyệt đối ở mức DB (không có unique index có điều kiện) nhưng đủ cho tải thực tế một bàn (vài request/giây tối đa) — chấp nhận theo đúng giới hạn 3 giờ của hạng mục, có thể siết thêm bằng migration riêng nếu phát sinh vấn đề thật.
- Không dùng `chrono`: nếu sau này (F-03 trở đi) cần hiển thị thời điểm mở phiên, bổ sung lúc đó bằng cách đọc cột `opened_at` qua kiểu có sẵn trong framework, không phải việc của F-02.
