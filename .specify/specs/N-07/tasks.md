# Danh sách Task: Tách route API theo làn

**Mã PBI**: N-07
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Lưu baseline `cargo run -- route:list` (3 route: `/api/health`, `/broadcasting/auth`, `/_workflow/resume`) vào `.specify/specs/N-07/evidence/route-list-truoc.txt` (đã dọn)

## Pha 2: Foundational

Không có.

## Pha 3: User Story 1 - Tách route theo làn (Ưu tiên: P1)

**Mục tiêu**: mỗi làn có module route rỗng riêng, `api.rs` chỉ gọi các module.
**Tiêu chí kiểm thử độc lập**: `route:list` không đổi; `cargo test` qua.

- [X] T002 [P] [US1] Tạo module rỗng `app/be/src/routes/api/accounts.rs` (làn A), `brand.rs` (B), `menu.rs` (C), `tables.rs` (D) với `pub fn routes(_route: &mut Router)`
- [X] T003 [P] [US1] Tạo module rỗng `app/be/src/routes/api/overrides.rs` (E), `customer.rs` (F), `orders.rs` (H), `service.rs` (S), `kds.rs` (K)
- [X] T004 [P] [US1] Tạo module rỗng `app/be/src/routes/api/calls.rs` (G), `realtime.rs` (RT), `reports.rs` (R), `pricing.rs` (Q), `approvals.rs` (P)
- [X] T005 [US1] Sửa `app/be/src/routes/api.rs`: khai báo 14 `pub mod`, `routes()` giữ `/health` rồi gọi lần lượt `<module>::routes(route)`
- [X] T006 [US1] Chạy `cargo run -- route:list`, lưu `.specify/specs/N-07/evidence/route-list-sau.txt` (đã dọn) và `diff` với bản trước (phải trống)

## Pha cuối: Polish & Cross-cutting

- [X] T007 Chạy `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test`, lưu kết quả vào `.specify/specs/N-07/evidence/test-output.txt` (đã dọn) và file test case `.specify/specs/N-07/evidence/test-cases.md`
- [X] T008 Cập nhật `app/be/CLAUDE.md` (quy ước module theo làn, bảng tên module) và `docs/lo-trinh.md`

## Sơ đồ phụ thuộc

T001 → T002–T004 (song song) → T005 → T006 → T007 → T008.

## Chiến lược triển khai

MVP = User Story 1 (duy nhất). Tổng 8 task; T002–T004 chạy song song.
