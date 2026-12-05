# Danh sách Task: Quy tắc Manager và trạm bếp

**Mã PBI**: A-08
**Nguồn**: plan.md, spec.md

## Pha 1: Kiểm thử trước

- [X] T001 Viết test tích hợp kịch bản 1–11 tại app/be/tests/staff_accounts.rs

## Pha 2: Cài đặt

- [X] T002 Thêm `STATIONS`, đầu vào `stations`, hàm `validate_kitchen` + unit test tại app/be/src/http/handlers/users.rs
- [X] T003 `store`: áp quy tắc Kitchen/trạm, ghi trạm, audit
- [X] T004 `update`: áp quy tắc, đổi/xóa trạm, audit

## Pha cuối: Polish

- [X] T005 [P] Cập nhật docs/yeu-cau-phi-chuc-nang.md
- [X] T006 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; log vào .specify/specs/A-08/evidence/

## Phụ thuộc

T001 → T002 → T003 → T004 → T005/T006.
