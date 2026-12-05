# Kế hoạch triển khai: Khóa/mở tài khoản, đặt lại mật khẩu

**Mã PBI**: A-09
**Liên kết spec**: .specify/specs/A-09/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: Rust 1.99 (`app/be`)
- Framework: Laravel for Rust 0.1.6 — `#[laravel::input]` + `Valid<T>`, `require_roles` (A-04), `branch_scope` (A-05), `audit::record` (N-10), tái dùng `load_account`, `forbidden_scope`, `StaffAccount` của A-07.
- Lưu trữ dữ liệu: MySQL, cột `users.active`, `users.password`, `users.remember_token` sẵn có; không migration.
- Kiểm thử: `cargo test` (MySQL thật), test tích hợp `tests/staff_status.rs`.
- Ràng buộc: lỗi theo `ApiError`; route cần session nằm ở nhóm `web` cùng `/users`.

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; đối chiếu `CLAUDE.md` gốc và `app/be/CLAUDE.md`.

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không multi-tenant | ✅ | Không thêm cột |
| Phạm vi chi nhánh, vai trò | ✅ | `require_roles(MANAGEMENT)` + `branch_scope`, Manager chỉ staff/kitchen |
| Lỗi JSON tiếng Việt | ✅ | `ApiError`, `InvalidInput` |
| Thao tác nhạy cảm ghi nhật ký | ✅ | `audit::record`, không ghi mật khẩu |

Sau thiết kế: không đổi — ✅.

## Giai đoạn 0 — Kết quả nghiên cứu

Xem `research.md`.

## Giai đoạn 1 — Thiết kế

- Mô hình dữ liệu: không đổi (`data-model.md`).
- Hợp đồng: `contracts/staff-status.md`.
- Chạy thử: `quickstart.md`.

Tóm tắt:
- Thêm vào `src/http/handlers/users.rs`: `deactivate` (`POST /users/{user}/deactivate`), `activate` (`POST /users/{user}/activate`), `reset_password` (`POST /users/{user}/password`), input `ResetPassword { password }`.
- Hàm dùng chung `load_manageable(actor, id)`: tìm người, kiểm Owner/phạm vi như `update` (Owner: 404 nếu không có; Manager: 403), Manager chỉ staff/kitchen, từ chối mục tiêu là owner, từ chối tự thao tác.
- Audit: `user.deactivate`, `user.activate`, `user.reset_password` (before/after `active`; không ghi mật khẩu).

## Cấu trúc dự án dự kiến

```
app/be/src/http/handlers/users.rs   (thêm 3 handler)
app/be/src/routes/web.rs            (3 route)
app/be/tests/staff_status.rs        (mới)
docs/yeu-cau-phi-chuc-nang.md       (ghi ngắn)
```

## Rủi ro & ngoại lệ có lý do

- Thu hồi phiên khi đặt lại mật khẩu: khóa tài khoản đã tự có hiệu lực vì `Accounts::find` lọc `active`; với đặt lại mật khẩu xoay `remember_token` (hủy "ghi nhớ đăng nhập"). Phiên session đang mở của người đó hết hạn theo vòng đời session; ghi nhận giới hạn nếu framework không hỗ trợ thu hồi phiên theo người dùng.
