# Tasks: Q-07 — API đọc lịch sử giá của món

- [x] T001 Thêm struct `PriceHistoryEntry`/`PriceHistoryList` và hàm `history()` trong `app/be/src/http/handlers/pricing.rs`: gọi `menu_items::find(id)` để 404 đúng chuẩn khi món không tồn tại, rồi `SELECT` từ `price_history` LEFT JOIN `branches`, JOIN `users` theo đúng truy vấn ở plan.md, trả `{"items": [...]}` mới nhất trước.
- [x] T002 Thêm route `GET /menu-items/{id}/price-history` vào `app/be/src/routes/web.rs`, nhóm `require_roles(MANAGEMENT)` (Owner + Manager, không qua `branch_scope`).
- [x] T003 [P] Test `app/be/tests/pricing.rs` (tạo mới nếu chưa có): món đã đổi giá chung và giá riêng → trả đủ, mới nhất trước, đúng `branch_id`/`branch_name`/`changed_by`.
- [x] T004 [P] Test: món chưa từng đổi giá → `items: []`, không lỗi.
- [x] T005 [P] Test: món không tồn tại → 404.
- [x] T006 [P] Test: role khách/bếp/chưa đăng nhập → 401/403 (theo middleware `MANAGEMENT`); Manager xem được dù chi nhánh đổi giá riêng không thuộc mình.
- [x] T007 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; ghi log tóm tắt vào `.specify/specs/Q-07/evidence/cargo-test.log`.
- [x] T008 Chụp hoặc ghi bằng chứng kết quả test (trích dòng `test result: ok` từ log) vào `.specify/specs/Q-07/evidence/testcases.md` mô tả từng ca đã qua.
