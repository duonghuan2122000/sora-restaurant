# Tasks: E-13 — Sửa race condition khi sửa giá riêng chi nhánh

- [x] T001 Sửa `app/be/src/http/handlers/branch_item_prices.rs` hàm `update`: bỏ `SELECT COUNT` + rẽ nhánh `if exists > 0 { UPDATE } else { INSERT }`, thay bằng một câu `INSERT INTO branch_item_overrides (...) VALUES (...) ON DUPLICATE KEY UPDATE price = VALUES(price), updated_at = NOW()` (dựa trên unique key `(branch_id, item_id)`).
- [x] T002 Thêm test đồng thời trong `app/be/tests/branch_item_prices.rs`: gửi 2 request `PUT /branches/{branch}/item-prices/{item}` cùng branch_id+item_id đồng thời (`tokio::join!`), assert cả hai trả 200 và giá riêng cuối cùng trong DB là giá của một trong hai request.
- [x] T003 Chạy `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test branch_item_prices 2>&1 | tail -40`, ghi log vào `.specify/specs/E-13/evidence/test-output.txt` (đã dọn).
- [x] T004 [P] Chụp/ghi bằng chứng kết quả test (trích dòng tổng kết `test result: ok` + số test pass) vào `.specify/specs/E-13/evidence/`.
