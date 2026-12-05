# Danh sách Task: CI backend

**Mã PBI**: N-19
**Nguồn**: plan.md, spec.md

## Pha 1: Setup
- [X] T001 Chuyển workflow scaffold từ app/be/.github/workflows/ci.yml sang .github/workflows/be-ci.yml

## Pha 2: Foundational
- [X] T002 Cấu hình trigger PR/push main với paths app/be/**, working-directory app/be, concurrency

## Pha 3: User Story 1 - Kiểm tra tự động mỗi PR (Ưu tiên: P1)
**Mục tiêu**: fmt, clippy -D warnings, test trên MySQL.
**Tiêu chí kiểm thử độc lập**: workflow hợp lệ YAML; fmt chạy qua cục bộ; lần chạy đầu trên PR xanh.
- [X] T003 [US1] Thêm service mysql:8, DATABASE_URL (root), APP_KEY, REVERB_APP_SECRET, Rust 1.99, các bước fmt/clippy/test trong .github/workflows/be-ci.yml
- [X] T004 [US1] Kiểm tra YAML hợp lệ và chạy `cargo fmt --check`; ghi bằng chứng vào .specify/specs/N-19/evidence/

## Pha cuối: Polish
- [X] T005 Ghi chú CI vào app/be/CLAUDE.md; cập nhật wiki và docs/lo-trinh.md

## Chiến lược
MVP = US1 duy nhất.
