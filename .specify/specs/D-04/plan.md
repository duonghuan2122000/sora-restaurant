# Kế hoạch triển khai: API tạo bàn hàng loạt (D-04)

**Mã PBI**: D-04 · **Phạm vi**: BE (app/be) · **Chế độ**: gọn (plan + tasks viết cùng lúc)

## File sẽ thêm/sửa

- `app/be/src/services/tables.rs`: thêm `check_bulk_names(names) -> Result<Vec<String>, Vec<String>>`. Trả về danh sách tên lỗi/trùng (cả trong lô, không phân biệt hoa thường). Thêm giới hạn `BULK_MAX = 50`.
- `app/be/src/http/handlers/tables.rs`: thêm handler `bulk_store` (POST `/branches/{branch}/tables/bulk`). Dùng lại `checked_input`-style cho từng tên, `rules::new_token()`, `audit::record` với `table.create`.
- `app/be/src/routes/web.rs`: thêm `route.post("/branches/{branch}/tables/bulk", tables::bulk_store);` ngay dưới route POST bàn, trong nhóm Manager + `require_branch`. Đặt trước route `{id}` để tránh xung đột (route `/tables/bulk` là POST, không trùng `{id}` POST nên an toàn).
- Test đơn vị trong `services/tables.rs` (cùng module `tests`).
- Test tích hợp trong `app/be/tests/` nếu có sẵn mẫu cho route bàn; nếu không có hạ tầng thì ghi nhận và chỉ có test đơn vị.

## Quyết định kỹ thuật

- **Body**: `{ "area_id": i64, "names": [string] }`. Số ghế/active dùng mặc định (4, true) như tạo bàn lẻ.
- **Kiểm tra trước, ghi sau**: validate toàn bộ lô (tên, trùng trong lô, khu vực thuộc chi nhánh, trùng với DB) trước khi mở transaction; nếu có lỗi → 422 với danh sách tên lỗi, không ghi gì.
- **Transaction**: `db::transaction(async |_tx| { ... })` bọc các INSERT. Nếu INSERT lỗi (ví dụ unique race) → rollback và trả 422 báo tên trùng.
- **Token**: `rules::new_token()` mỗi bàn; với unique index toàn hệ thống, nếu lỗi token thì thử lại tối đa 3 lần trong cùng transaction (giống D-03).
- **Audit**: sau khi commit, ghi một `table.create` cho mỗi bàn (đồng bộ với `store`).
- **Trả về**: 201 với mảng bàn vừa tạo (cùng struct `Table`), thứ tự theo `names`.

## Rủi ro / BR liên quan

- Race giữa kiểm tra và INSERT: xử lý bằng unique index `(branch_id, name_key)` nếu có trong migration D-03; nếu không có, transaction + kiểm tra lại trong tx.
- Không đổi migration. Nếu migration D-03 không có unique index tên, ghi rõ trong wiki-note và dựa vào kiểm tra trong transaction.
- BR: tên bàn không trùng trong chi nhánh; token ≥ 12 ký tự và unique; audit mọi thay đổi bàn.
