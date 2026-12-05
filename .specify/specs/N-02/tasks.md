# Danh sách Task: Spike lưu file trên Garage

**Mã PBI**: N-02
**Nguồn**: plan.md, spec.md, research.md, quickstart.md

## Pha 1: Setup

- [X] T001 Dựng Garage đơn nút (garage.toml, layout, 2 bucket `sora-media`/`sora-private`, key, website cho `sora-media`) và ghi lệnh vào `.specify/specs/N-02/evidence/setup.md`

## Pha 2: Foundational

- [X] T002 Thêm biến `AWS_*` cho Garage vào `app/be/.env.example` (không chứa bí mật thật)

## Pha 3: User Story 1 - Ba khả năng chạy được với Garage (Ưu tiên: P1)

**Mục tiêu**: tải lên tạm, URL công khai, URL tạm 5 phút đều chạy được.
**Tiêu chí kiểm thử độc lập**: bài thử ba kịch bản qua.

- [X] T003 [US1] Viết bài thử `#[ignore]` tại `app/be/tests/garage_spike.rs` cho tải lên tạm + URL công khai + URL tạm + từ chối khi thiếu chữ ký/hết hạn
- [X] T004 [US1] Chạy bài thử với Garage, lưu log và file test case vào `.specify/specs/N-02/evidence/`

## Pha cuối: Polish & Cross-cutting

- [X] T005 Cập nhật `docs/yeu-cau-phi-chuc-nang.md` mục 1.3 với cấu hình đã kiểm chứng, và xử lý ghi chú rủi ro ở cuối file
- [X] T006 Chạy `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` tại `app/be`

## Sơ đồ phụ thuộc

T001 → T002 → T003 → T004 → T005, T006.

## Chiến lược triển khai

MVP là toàn bộ US1 (spike nhỏ, một story).
