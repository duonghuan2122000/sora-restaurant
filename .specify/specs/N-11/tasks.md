# Danh sách Task: Dữ liệu mẫu ban đầu

**Mã PBI**: N-11
**Nguồn**: plan.md, spec.md, research.md, data-model.md, quickstart.md

## Pha 1: Setup

- [X] T001 Thêm module seeders vào `app/be/src/lib.rs` (`#[path = "../database/seeders/mod.rs"] pub mod seeders;`) và tạo `app/be/database/seeders/mod.rs` với seeder tổng `database` (`default, without_events`) gọi lần lượt `branches()` rồi `users()`

## Pha 2: Foundational

- [ ] T002 Kiểm tra môi trường chạy được `cargo build`/`cargo test` trên MySQL (`app/be/.env.testing`); ghi lại nếu không dựng được MySQL

## Pha 3: User Story 1 - Một lệnh có đủ dữ liệu mẫu (Ưu tiên: P1)

**Mục tiêu**: 1 thương hiệu, 2 chi nhánh, 4 người dùng mỗi vai trò một, phân công đúng, chạy lại không trùng.
**Tiêu chí kiểm thử độc lập**: `migrate:fresh --seed` rồi `db:seed` lần hai, số bản ghi 1/2/4/4.

- [X] T003 [P] [US1] Viết `app/be/database/seeders/branches.rs`: seeder `branches` chèn `brand_settings` (chỉ khi bảng trống) và 2 chi nhánh `sora-q1`, `sora-q3` (bỏ qua nếu `code` đã có, `auto_confirm=false`)
- [X] T004 [US1] Viết `app/be/database/seeders/users.rs`: seeder `users` (gọi `super::branches()` trước) tạo 4 người dùng owner/manager/staff/kitchen (bỏ qua nếu email đã có, mật khẩu băm bcrypt) và `user_branches` (manager→q1,q3; staff→q1; kitchen→q1; bỏ qua nếu đã có)
- [X] T005 [US1] Viết `app/be/tests/seeders.rs`: test seed từ DB sạch có 1/2/4/4 bản ghi, vai trò đủ, `auto_confirm=false`, mật khẩu không thô và khớp; test chạy seed hai lần không đổi số lượng
- [ ] T006 [US1] Chạy `cargo run -- migrate:fresh --seed` và `db:seed`; lưu log vào `.specify/specs/N-11/evidence/`

## Pha cuối: Polish & Cross-cutting

- [X] T007 Ghi lệnh seed và mật khẩu mẫu (chỉ dev) vào `app/be/CLAUDE.md`; cập nhật `docs/` nếu liên quan
- [ ] T008 Chạy `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test`; lưu log và file test case vào `.specify/specs/N-11/evidence/`

## Sơ đồ phụ thuộc

T001 → T002 → T003 → T004 → T005 → T006 → T007 → T008.

## Chiến lược triển khai

- MVP: toàn bộ User Story 1 (chỉ có một story).
