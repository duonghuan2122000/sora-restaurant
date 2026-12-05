# Danh sách Task: Danh sách / tạo / sửa nhân viên

**Mã PBI**: A-07
**Nguồn**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

## Pha 1: Setup

- [X] T001 Khai báo module `users` trong app/be/src/http/handlers/mod.rs

## Pha 2: Foundational

- [X] T002 Viết kiểu `StaffAccount`, hàm nạp nhân viên kèm chi nhánh và hàm quy tắc phạm vi (`can_manage`, chuẩn hóa email/phone) + unit test tại app/be/src/http/handlers/users.rs

## Pha 3: User Story 1 - Xem danh sách nhân viên (Ưu tiên: P1)

**Mục tiêu**: Owner thấy mọi người, Manager chỉ người của chi nhánh mình, có lọc và phân trang.
**Tiêu chí kiểm thử độc lập**: Manager A không thấy người chỉ ở chi nhánh B.

- [X] T003 [US1] Viết handler `index` (lọc role/branch/active/q, phân trang) tại app/be/src/http/handlers/users.rs
- [X] T004 [US1] Đăng ký `GET /users` với `require_roles(MANAGEMENT)` tại app/be/src/routes/web.rs

## Pha 4: User Story 2 - Tạo nhân viên (Ưu tiên: P1)

**Mục tiêu**: tạo tài khoản đăng nhập được ngay, có kiểm tra dữ liệu và giới hạn Manager.
**Tiêu chí kiểm thử độc lập**: tạo staff chi nhánh A rồi đăng nhập thành công.

- [X] T005 [US2] Viết handler `store` (validate, trùng email/phone, chi nhánh tồn tại, giới hạn Manager, nhật ký) tại app/be/src/http/handlers/users.rs
- [X] T006 [US2] Đăng ký `POST /users` tại app/be/src/routes/web.rs

## Pha 5: User Story 3 - Sửa nhân viên (Ưu tiên: P2)

**Mục tiêu**: sửa một phần thông tin và chi nhánh, đúng phạm vi.
**Tiêu chí kiểm thử độc lập**: Manager sửa người ngoài chi nhánh → 403.

- [X] T007 [US3] Viết handler `update` (Sometimes, đổi vai trò chỉ Owner, thay tập chi nhánh giữ trạm, nhật ký) tại app/be/src/http/handlers/users.rs
- [X] T008 [US3] Đăng ký `PATCH /users/{user}` tại app/be/src/routes/web.rs
- [X] T009 [US1] [US2] [US3] Test tích hợp các kịch bản chấp nhận 1–11 và trường hợp biên tại app/be/tests/staff_accounts.rs

## Pha cuối: Polish & Cross-cutting

- [X] T010 [P] Ghi ngắn API nhân viên vào docs/yeu-cau-phi-chuc-nang.md
- [X] T011 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; lưu log vào .specify/specs/A-07/evidence/

## Sơ đồ phụ thuộc

T001 → T002 → US1 (T003, T004) → US2 (T005, T006) → US3 (T007, T008) → T009 → T010/T011. Các story dùng chung file `users.rs` nên làm tuần tự.

## Chiến lược triển khai

- MVP: User Story 1 + 2; US3 ngay sau trong cùng hạng mục.
- T010 chạy song song được với T009 (khác file).
