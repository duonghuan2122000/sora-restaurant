# Danh sách Task: F-02 — Quét QR mở hoặc tham gia phiên bàn

**Mã PBI**: F-02
**Nguồn**: plan.md, spec.md, contracts/scan.md

## Pha 1: Setup

- [X] T001 Tạo module `app/be/src/services/table_sessions.rs` (hằng `TOKEN_LEN`, hàm `new_token()`) và khai báo `pub mod table_sessions;` trong `app/be/src/services/mod.rs`

## Pha 2: Foundational

- [X] T002 Tạo handler rỗng `app/be/src/http/handlers/customer_sessions.rs` và khai báo `pub mod customer_sessions;` trong `app/be/src/http/handlers/mod.rs`
- [X] T003 Đăng ký route `POST /customer/scan/{token}` trong `app/be/src/routes/api/customer.rs`, gọi `customer_sessions::scan`

## Pha 3: User Story 1 - Mở/tham gia phiên khi mọi điều kiện hợp lệ (Ưu tiên: P1)

**Mục tiêu**: Quét QR hợp lệ của bàn đang bật, chi nhánh đang hoạt động → tạo phiên mới hoặc trả về phiên đang mở, không bao giờ tạo hai phiên mở cho một bàn.
**Tiêu chí kiểm thử độc lập**: kịch bản chấp nhận 1, 2, 3, 7, 8 của spec.md.

- [X] T004 [US1] Trong `app/be/src/http/handlers/customer_sessions.rs`: hàm tải bàn theo `qr_token` kèm chi nhánh (`SELECT tables.id, tables.branch_id, tables.active, tables.name, branches.code, branches.name, branches.status ...`)
- [X] T005 [US1] Trong cùng file: hàm `scan` — mở `db::transaction`, `SELECT ... FROM table_sessions WHERE table_id = {id} AND status = 'open' FOR UPDATE`; có → dùng phiên đó (`joined = true`); không có → `INSERT` phiên mới dùng `services::table_sessions::new_token()` (thử lại tối đa 3 lần nếu trùng `token`, theo mẫu `tables::store`), `joined = false`; trả JSON theo `contracts/scan.md` (`201` khi tạo mới, `200` khi tham gia)
- [X] T006 [US1] Viết `app/be/tests/customer_scan.rs`: tạo bàn/chi nhánh active qua `db::query!`, test tạo phiên mới (201), test quét lại nhận đúng phiên cũ (200, cùng token), test bàn đã có phiên `closed` trước đó vẫn tạo phiên `open` mới (không tái dùng phiên cũ)

## Pha 4: User Story 2 - Từ chối đúng 3 trường hợp lỗi (Ưu tiên: P1)

**Mục tiêu**: Mã QR sai / bàn tắt / chi nhánh không hoạt động trả về 3 mã lỗi riêng, không tạo phiên.
**Tiêu chí kiểm thử độc lập**: kịch bản chấp nhận 4, 5, 6 của spec.md.

- [X] T007 [US2] Trong `app/be/src/http/handlers/customer_sessions.rs`: thêm 3 nhánh lỗi dùng `ApiError::abort` — token không khớp bàn nào → `404 invalid_qr_token`; bàn `active = false` → `409 table_inactive`; chi nhánh `status != 'active'` → `409 branch_unavailable`
- [X] T008 [US2] Bổ sung test vào `app/be/tests/customer_scan.rs`: token không tồn tại (404 `invalid_qr_token`), bàn tắt (409 `table_inactive`), chi nhánh `paused` và chi nhánh `closed` (409 `branch_unavailable` cho cả hai), xác nhận không có dòng `table_sessions` mới được tạo trong 3 trường hợp lỗi

## Pha cuối: Polish & Cross-cutting

- [X] T009 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (lọc `customer_scan`) — lưu log vào `.specify/specs/F-02/evidence/`
- [X] T010 Viết `.specify/specs/F-02/wiki-note.md` (≤ 25 dòng, chế độ `--batch`: không sửa `wiki/`/`docs/lo-trinh.md` trực tiếp)

## Sơ đồ phụ thuộc

T001 → T002 → T003 → US1 (T004, T005, T006) → US2 (T007, T008) → T009 → T010. Toàn bộ task đụng cùng vài file nhỏ (handler, routes, services, 1 file test) nên làm tuần tự, không có task `[P]`.

## Chiến lược triển khai

- MVP: US1 (mở/tham gia phiên khi hợp lệ) — đủ để F-03 vào menu trong trường hợp bình thường.
- Tăng dần: thêm US2 để có đủ 3 mã lỗi theo tiêu chí xong của hạng mục lộ trình (BR-15, mã lỗi riêng).
