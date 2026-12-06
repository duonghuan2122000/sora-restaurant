# Kế hoạch triển khai: Khách gọi nhân viên

**Mã PBI**: G-01
**Liên kết spec**: .specify/specs/G-01/spec.md
**Ngày tạo**: 2026-12-06

## Ngữ cảnh kỹ thuật

| Hạng mục | Giá trị |
|---|---|
| Ngôn ngữ / Runtime | Rust, Laravel for Rust 0.1.6 |
| Framework / Thư viện chính | `laravel::db`, `laravel::rate_limit` (đã dùng ở `auth.rs`), `laravel::validation` |
| Lưu trữ dữ liệu | MySQL — bảng mới `service_requests` (đã có trong mô hình dữ liệu docs/nghiep-vu.md mục 8) |
| Kiểm thử | `cargo test` (MySQL `.refresh_database()`), test migration + test handler |
| Nền tảng triển khai | API JSON, route lane `calls` (`src/routes/api/calls.rs`) |
| Ràng buộc hiệu năng | Server tính lại mọi điều kiện chặn (trùng loại, 30s, rate limit) trong 1 transaction/khóa dòng để tránh race khi gửi đồng thời |
| Ràng buộc khác | Không đụng FE (G-02/G-03 ngoài phạm vi); không có broadcast realtime trong phạm vi này |

## Giai đoạn 0 — Nghiên cứu

- **Quyết định**: Dùng cột `table_id` (suy ra từ `table_sessions.table_id` qua token) trong `service_requests` để chặn trùng/chống spam theo **bàn**, không theo `session_id`, dù bảng lưu `session_id` làm khóa ngoại chính (đúng theo mô hình dữ liệu đã định ở docs/nghiep-vu.md mục 8: `service_requests(id, session_id, type, note, status, created_at, handled_by)`). **Lý do**: tiêu chí xong ghi "mỗi loại 1 yêu cầu mở/bàn"; một bàn tại một thời điểm chỉ có tối đa 1 phiên `open` (F-01) nên lọc theo `session_id` của phiên `open` hiện tại cho cùng kết quả mà không cần thêm cột `table_id` trùng lặp — join qua `table_sessions` khi truy vấn. **Phương án khác**: thêm cột `table_id` denormalize vào `service_requests` để truy vấn không cần join — không chọn vì mô hình dữ liệu đã chốt ở docs/nghiep-vu.md không có cột này và việc join không ảnh hưởng hiệu năng ở quy mô 1 chuỗi quán.
- **Quyết định**: Chặn trùng loại đang mở + chống spam 30s thực hiện bằng truy vấn `SELECT ... FOR UPDATE` khóa theo `session_id` trong 1 `db::transaction`, theo đúng pattern khóa dòng đã dùng ở `customer_sessions::open_session_for_update`. **Lý do**: tránh race khi 2 người cùng bàn gửi đồng thời (kịch bản chấp nhận 1 trong spec). **Phương án khác**: unique index DB — khó vì "đang mở" (`pending`/`acknowledged`) là điều kiện động theo `status`, và chống spam 30s cần so sánh thời gian, không biểu diễn được bằng unique index đơn giản.
- **Quyết định**: Rate limit chung dùng `laravel::rate_limit::attempt` (tính mọi lượt gửi, kể cả bị chặn trùng/cooldown — khác với `check`+`hit` của `auth::login` vốn chỉ tính lượt thất bại) theo khóa `service-request:{session_token}`, giới hạn 10 lượt / 5 phút. **Lý do**: FR-004 không có số cụ thể trong lộ trình, chọn mức đủ rộng cho sử dụng thật, đủ hẹp để chặn spam hàng loạt vượt ngoài chặn 30s/loại; tính cả lượt bị chặn trùng để một khách bấm liên tục không "lách" được hạn mức. **Phương án khác**: rate limit theo IP — không dùng vì nhiều bàn/nhiều khách có thể chung IP mạng quán, dễ chặn nhầm khách khác.

## Giai đoạn 1 — Thiết kế

- **Mô hình dữ liệu**: migration mới `create_service_requests_table`:
  - `id`, `foreign_id("session_id").references("table_sessions")`, `string("type")` (`call_staff`/`need_item`/`other`), `text("note").nullable()`, `string("status").default("pending")`, `foreign_id("handled_by").nullable().references("users").null_on_delete()`, `timestamp("handled_at").nullable()`, `timestamps()`.
  - Index `["session_id", "type", "status"]` để truy vấn chặn trùng nhanh.
- **Hợp đồng giao diện**: `POST /customer/sessions/{token}/service-requests` — `{token}` là `table_sessions.token` (khách giữ từ F-02). Body: `{ "type": "call_staff"|"need_item"|"other", "note"?: string }`. Trả `201` kèm bản ghi yêu cầu khi thành công; `404 invalid_session_token` token không tồn tại; `409 session_closed` phiên đã đóng; `409 duplicate_request` còn yêu cầu cùng loại đang mở; `429 too_many_requests` (chống spam 30s hoặc vượt rate limit — phân biệt qua `code`: `request_cooldown` cho 30s, `too_many_requests` cho rate limit chung).
- **Kịch bản khởi động nhanh**: xem `quickstart.md` không tạo riêng (hạng mục nhỏ); test tích hợp trong `tests/service_requests.rs` đóng vai trò minh họa luồng.

## Cấu trúc dự án dự kiến

```text
app/be/database/migrations/2026_12_06_000030_create_service_requests_table.rs   (mới)
app/be/src/http/handlers/service_requests.rs                                     (mới) — handler customer::create
app/be/src/routes/api/calls.rs                                                   (sửa) — thêm route POST .../service-requests
app/be/tests/service_requests.rs                                                 (mới)
docs/nghiep-vu.md                                                                 (không sửa — mô hình dữ liệu đã khớp sẵn)
```

## Rủi ro & ngoại lệ có lý do

- Thứ tự migration phải sau `table_sessions` (F-01, đã có) — dùng timestamp mới nhất trong thư mục để đảm bảo chạy sau.
- `rate_limit` key dùng token phiên (không đăng nhập) — token lộ ra client nhưng đã được coi là bí mật đủ dùng từ F-02 (token ngẫu nhiên 24 ký tự), chấp nhận được vì không bảo vệ dữ liệu nhạy cảm, chỉ chặn spam.
