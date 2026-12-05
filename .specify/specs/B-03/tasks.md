# Danh sách Task: API danh sách / tạo / sửa chi nhánh

**Mã PBI**: B-03
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [x] T001 Thêm module rỗng `app/be/src/services/branches.rs` (đăng ký trong `app/be/src/services/mod.rs`) và `app/be/src/http/handlers/branches.rs` (đăng ký trong `handlers/mod.rs`)

## Pha 2: Foundational

- [x] T002 [P] Quy tắc kiểm tra thuần `clean_code`, `clean_name`, `clean_address`, `clean_phone` kèm unit test trong `app/be/src/services/branches.rs`

## Pha 3: User Story 1 - Owner tạo/sửa chi nhánh (Ưu tiên: P1)

**Mục tiêu**: Owner tạo, sửa chi nhánh với mã duy nhất an toàn URL; vai trò khác bị chặn.
**Tiêu chí kiểm thử độc lập**: `cargo test --test branches`.

- [x] T003 [US1] Viết test tích hợp `app/be/tests/branches.rs` (tạo, mã trùng, mã sai dạng, validation 422, sửa, đổi sang mã của chi nhánh khác, 403/401, 404, mặc định, nhật ký)
- [x] T004 [US1] Handler `store`, `update` trong `app/be/src/http/handlers/branches.rs` (ghi nhật ký `branch.create`/`branch.update`)
- [x] T005 [US1] Route `POST /branches`, `PUT /branches/{branch}` nhóm Owner trong `app/be/src/routes/web.rs`

## Pha 4: User Story 2 - Xem danh sách/chi tiết theo phạm vi (Ưu tiên: P1)

- [x] T006 [US2] Handler `index`, `show` (lọc theo `branch_scope`) và route `GET /branches`, `GET /branches/{branch}` (MANAGEMENT + `require_branch`) trong `web.rs`; test Manager chỉ thấy chi nhánh được giao, Staff/Kitchen 403

## Pha cuối: Polish

- [x] T007 `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` toàn bộ; lưu bằng chứng vào `.specify/specs/B-03/evidence/`
- [x] T008 Cập nhật docs/nghiep-vu.md, wiki, docs/lo-trinh.md

## Sơ đồ phụ thuộc

T001 → T002 → T003/T004/T005 (US1) → T006 (US2) → T007 → T008.

## Chiến lược triển khai

MVP: US1 rồi US2; tất cả nằm trong một lần làm.
