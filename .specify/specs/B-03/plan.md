# Kế hoạch triển khai: B-03

**Mã PBI**: B-03
**Liên kết spec**: .specify/specs/B-03/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Rust / Laravel for Rust 0.1.6, MySQL; bảng `branches` đã có (N-08, cột `code` unique) — không thêm migration.
- Test: `cargo test` trên MySQL thật (`tests/branches.rs`), theo mẫu `tests/brand.rs`.
- Không có `.specify/memory/constitution.md`; ràng buộc lấy từ `CLAUDE.md` (tiếng Việt, chỉ làm đúng B-03, ghi nhật ký thao tác nhạy cảm).

## Kiểm tra theo hiến pháp dự án

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không multi-tenant, dữ liệu vận hành gắn branch | ✅ | Chỉ dùng bảng `branches` |
| Manager chỉ thấy chi nhánh được giao | ✅ | `branch_scope` / `require_branch` (A-05) |
| Thao tác nhạy cảm ghi nhật ký | ✅ | `audit::record` (N-10) |

## Giai đoạn 0 — Nghiên cứu

Không có điểm NEEDS CLARIFICATION. Quyết định: reuse middleware A-04/A-05 và mẫu handler `categories.rs`; không tạo `research.md`.

## Giai đoạn 1 — Thiết kế

Route nhóm `web` (session + CSRF) trong `src/routes/web.rs`:
- `GET /branches` — `require_roles(MANAGEMENT)`; lọc theo `branch_scope` (Owner: tất cả; Manager: chi nhánh được giao), sắp theo tên.
- `GET /branches/{branch}` — `require_roles(MANAGEMENT)` + `require_branch` (Manager không được giao → 403; Owner chi nhánh không tồn tại → 404).
- `POST /branches`, `PUT /branches/{branch}` — `require_roles(OWNER)`. PUT thay toàn bộ 4 trường (code, name, address, phone); chi nhánh không tồn tại → 404.

Handler `src/http/handlers/branches.rs`, quy tắc kiểm tra thuần ở `src/services/branches.rs` (có unit test): `clean_code` (trim, 3–50 ký tự, regex `^[a-z0-9]+(-[a-z0-9]+)*$` kiểm thủ công), `clean_name` (bắt buộc, ≤100), `clean_address` (≤255, rỗng→NULL), `clean_phone` (rỗng→NULL; tùy chọn `+` đầu rồi 8–15 chữ số). Mã trùng (loại trừ chính nó) → 422 trường `code`. Lỗi 422 theo trường, tiếng Việt.

Phản hồi chi nhánh: `id, code, name, address, phone, status, ordering_enabled, auto_confirm`. Tạo → 201, mặc định theo cột DB (status active, auto_confirm false, ordering_enabled true). Ghi nhật ký `branch.create` / `branch.update` (có `branch_id`, before/after).

## Cấu trúc file

- `app/be/src/http/handlers/branches.rs` (mới), `handlers/mod.rs`
- `app/be/src/services/branches.rs` (mới), `services/mod.rs`
- `app/be/src/routes/web.rs`
- `app/be/tests/branches.rs` (mới)
- Cập nhật docs/nghiep-vu.md (hợp đồng API ngắn), wiki, docs/lo-trinh.md

## Rủi ro

- Đua tạo trùng mã: unique index ở DB là lưới an toàn cuối; lỗi duplicate được ánh xạ về 422 `code`.
