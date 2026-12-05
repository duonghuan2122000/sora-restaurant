# Kế hoạch triển khai: Danh sách / tạo / sửa nhân viên

**Mã PBI**: A-07
**Liên kết spec**: .specify/specs/A-07/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: Rust 1.99 (`app/be`)
- Framework: Laravel for Rust 0.1.6 — `#[laravel::input]` + `Valid<T>`, `#[laravel::query]` + `Query<T>`, `Sometimes<T>`, `require_roles` (A-04), `branch_scope` (A-05), `audit::record` (N-10).
- Lưu trữ dữ liệu: MySQL, bảng `users`, `user_branches`, `branches` sẵn có; không migration.
- Kiểm thử: `cargo test` (MySQL thật), test tích hợp `tests/staff_accounts.rs`.
- Ràng buộc: lỗi theo quy ước N-12 (`ApiError`); route cần session nằm ở nhóm `web`; tiền/giá không liên quan.

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; đối chiếu `CLAUDE.md` gốc và `app/be/CLAUDE.md`.

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không multi-tenant, dữ liệu gắn `branch_id` | ✅ | Lọc theo `user_branches.branch_id` |
| Vai trò owner/manager/staff/kitchen | ✅ | `require_roles(MANAGEMENT)` + phạm vi `branch_scope` |
| Lỗi JSON `{code,message,errors}` tiếng Việt | ✅ | `ApiError`, `InvalidInput` |
| Thao tác nhạy cảm ghi nhật ký | ✅ | `audit::record`, không ghi mật khẩu |
| Không tự ý đổi quyết định đã chốt | ✅ | Không đụng thanh toán, tenant, duyệt món |

Sau thiết kế: không đổi — ✅.

## Giai đoạn 0 — Kết quả nghiên cứu

Xem `research.md`.

## Giai đoạn 1 — Thiết kế

- Mô hình dữ liệu: không đổi (xem `data-model.md`).
- Hợp đồng giao diện: `contracts/staff-accounts.md`.
- Kịch bản chạy thử: `quickstart.md`.

Tóm tắt:
- `src/http/handlers/users.rs` (mới): `index`, `store`, `update`; kiểu `StaffAccount` (JSON trả về).
- `src/routes/api/accounts.rs` không dùng (route cần session nằm ở `src/routes/web.rs`); thêm nhóm `route.middleware(require_roles(MANAGEMENT)).group(...)` với `GET /users`, `POST /users`, `PATCH /users/{user}`.
- Quy tắc phạm vi (hàm riêng, dễ test): `can_manage(actor_scope, target_role, target_branches)`; Manager chỉ staff/kitchen và chi nhánh trong phạm vi; Owner mọi thứ trừ tài khoản owner.
- Lưu: tạo user bằng `create!`, thay đổi chi nhánh bằng `DELETE`/`INSERT` trên `user_branches` trong transaction nếu có; ghi `audit_logs`.

## Cấu trúc dự án dự kiến

```
app/be/src/http/handlers/mod.rs        (khai báo module users)
app/be/src/http/handlers/users.rs      (mới)
app/be/src/routes/web.rs               (route /users)
app/be/tests/staff_accounts.rs         (mới)
docs/yeu-cau-phi-chuc-nang.md          (ghi ngắn API nhân viên)
```

## Rủi ro & ngoại lệ có lý do

- Framework beta: cú pháp `Sometimes`, `unique(... ignore)`, truy vấn `IN` có thể khác dự kiến → build sớm; nếu quy tắc `unique` không dùng được cho `ignore` theo route thì kiểm thủ công trong handler và trả `InvalidInput`.
- Phạm vi Manager nhờ A-08 hoàn thiện: nay chỉ giới hạn tối thiểu (xem spec, Giả định).
