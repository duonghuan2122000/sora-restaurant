# Kế hoạch triển khai: Lưu trữ người dùng và phân công chi nhánh

**Mã PBI**: N-09
**Liên kết spec**: .specify/specs/N-09/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

Rust 1.99, Laravel for Rust 0.1.6, MySQL; kiểm thử `cargo test` với `.refresh_database()`. Chỉ migration + cập nhật model `User`; không API; không cột tenant.

## Kiểm tra theo hiến pháp dự án

Không có constitution; áp dụng `CLAUDE.md`: không multi-tenant (đạt), role đúng 4 giá trị (đạt), không thanh toán (không liên quan).

## Giai đoạn 0 — Nghiên cứu: xem `research.md`

## Giai đoạn 1 — Thiết kế: `data-model.md`, `quickstart.md` (không có contracts vì không có API)

## Cấu trúc dự án dự kiến

```text
app/be/database/migrations/2026_12_05_000005_alter_users_add_role_phone_active.rs  (mới)
app/be/database/migrations/2026_12_05_000006_create_user_branches_table.rs        (mới)
app/be/src/models/user.rs                                                          (thêm field)
app/be/tests/users_and_user_branches.rs                                            (mới)
```

## Rủi ro

- Đổi `email` sang nullable ảnh hưởng kiểu `String` trong model/handler → chuyển `Option<String>` và sửa chỗ dùng.
- Môi trường chưa có MySQL cục bộ → dùng docker nếu có.
