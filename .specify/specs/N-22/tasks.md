# Danh sách Task: Nén ảnh WebP ≤ 300 KB, cắt vuông

**Mã PBI**: N-22
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Thêm crate `image`, `webp` vào `app/be/Cargo.toml`; tạo `src/services/mod.rs`, đăng ký trong `src/lib.rs`

## Pha 2: User Story 1 - Chuẩn hóa ảnh (Ưu tiên: P1)

- [X] T002 [US1] Cài và unit test `app/be/src/services/images.rs` (cắt vuông, resize, nén lossy ≤ 300 KB)
- [X] T003 [US1] Nối vào `POST /uploads/confirm` trong `app/be/src/http/handlers/uploads.rs` (ghi `.webp`, xóa gốc, lỗi giải mã → 422)
- [X] T004 [US1] Thêm test tích hợp vào `app/be/tests/uploads.rs`

## Pha cuối: Polish

- [X] T005 Cập nhật `docs/yeu-cau-phi-chuc-nang.md`
- [X] T006 `cargo fmt --check`, `clippy`, `cargo test`; lưu bằng chứng vào `.specify/specs/N-22/evidence/`

## Phụ thuộc

T001 → T002 → T003 → T004 → T005, T006.
