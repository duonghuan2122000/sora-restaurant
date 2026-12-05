# Kế hoạch triển khai: Giới hạn số lần đăng nhập sai

**Mã PBI**: A-02
**Liên kết spec**: .specify/specs/A-02/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: Rust 1.99
- Framework: Laravel for Rust 0.1.6 — `laravel::rate_limit` (`check`, `hit`, `clear`, `Limit::per`)
- Lưu trữ dữ liệu: cache store mặc định (`memory`); không migration
- Kiểm thử: `#[laravel::test]` trên MySQL, `.with_ip(..)`, `app.travel(..)`
- Ràng buộc khác: lỗi JSON theo quy ước N-12 (`too_many_requests`, 429)

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; đối chiếu `CLAUDE.md` + `app/be/CLAUDE.md`:

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không multi-tenant, không đổi nghiệp vụ đã chốt | ✅ | Chỉ thêm bảo vệ đăng nhập |
| Đọc tài liệu framework đúng phiên bản | ✅ | Theo `docs/authentication.md#throttling-login-attempts` |
| Handler gọn, không lớp trừu tượng thừa | ✅ | Logic nằm trong `auth::login` |
| Lỗi JSON tiếng Việt theo quy ước | ✅ | Bổ sung nhánh `TooManyAttempts` trong `error.rs` |
| fmt / clippy / test qua | ✅ | Kiểm ở bước implement |

## Giai đoạn 0 — Kết quả nghiên cứu

Xem `research.md`.

## Giai đoạn 1 — Thiết kế

- Không có thực thể dữ liệu mới (bỏ `data-model.md`).
- Hợp đồng: `contracts/auth-login-throttle.md`.
- Kịch bản kiểm thử nhanh: `quickstart.md`.

## Cấu trúc dự án dự kiến

```
app/be/src/http/handlers/auth.rs   # login: check/hit/clear 2 khóa
app/be/src/http/error.rs           # 429: thông báo kèm số giây + giữ Retry-After
app/be/tests/auth_throttle.rs      # test kịch bản 1–6
docs/yeu-cau-phi-chuc-nang.md      # ghi chính sách khóa, bỏ "giới hạn đã biết" Retry-After
```

## Rủi ro & ngoại lệ có lý do

- Cache `memory` mất khi khởi động lại và không chia sẻ giữa nhiều tiến trình — chấp nhận ở quy mô hiện tại (1 tiến trình); đổi `CACHE_STORE=database|redis` khi chạy nhiều bản.
- IP sau reverse proxy phụ thuộc cấu hình proxy tin cậy khi triển khai.
