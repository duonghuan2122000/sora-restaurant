# Mô hình dữ liệu: Nhân viên xử lý yêu cầu (G-03)

**Mã PBI**: G-03
**Liên kết spec**: .specify/specs/G-03/spec.md

Không thêm migration mới — dùng bảng `service_requests` đã tạo ở G-01:

| Trường | Kiểu | Ghi chú |
|---|---|---|
| `id` | bigint PK | |
| `session_id` | FK `table_sessions` | Phiên bàn gửi yêu cầu |
| `type` | string | `call_staff` / `need_item` / `other` |
| `note` | text null | Ghi chú khách nhập (≤ 500 ký tự, kiểm ở G-01) |
| `status` | string, default `pending` | `pending` → `acknowledged` → `resolved`; `cancelled` không dùng ở G-03 |
| `handled_by` | FK `users` null | Nhân viên thực hiện thao tác thành công gần nhất |
| `handled_at` | timestamp null | Thời điểm thao tác thành công gần nhất |
| `created_at` / `updated_at` | timestamp | |

## Chuyển trạng thái

```text
pending --(acknowledge: staff)--> acknowledged --(resolve: staff)--> resolved
pending --(resolve: staff)------> resolved
resolved / cancelled --(mọi thao tác)--> 409 (không đổi)
```

- Mọi chuyển trạng thái ghi `handled_by = user.id`, `handled_at = NOW()`, `updated_at = NOW()`.
- Chỉ áp dụng khi phiên bàn còn `open`; phiên `closed` → `409 session_closed`.
- Bàn trên sơ đồ (`table_map.rs`) được tính trạng thái `calling` khi còn yêu cầu `status = 'pending'` của phiên đang mở; `acknowledged` không còn tính.
