# Wiki note — D-04: API tạo bàn hàng loạt

- Đã làm: `POST /branches/{branch}/tables/bulk` (nhóm Manager + require_branch, cạnh route bàn trong `app/be/src/routes/web.rs`).
- Body: `{ "area_id": number, "names": [string] }`; tối đa 50 tên mỗi lô; tên làm sạch như bàn lẻ (1–30 ký tự).
- File code chính: `app/be/src/http/handlers/tables.rs` (`bulk_store`, `clashing_names`), `app/be/src/services/tables.rs` (`check_bulk_names`, `BULK_MAX`).
- Quy tắc mới: trùng tên (không phân biệt hoa thường) trong lô hoặc với bàn đã có → 422 nêu đúng tên, không tạo bàn nào; ghi trong transaction; audit `table.create` từng bàn sau khi commit.
- Quyết định tự chọn: body nhận danh sách tên tường minh (dãy B01–B20 do FE sinh ở D-05); số ghế 4 và bật mặc định; giới hạn 50 bàn/lô; không retry token trong transaction (token 24 ký tự, unique).
- Migration D-03 có unique `(branch_id, name_key)` nên race giữa kiểm tra và ghi vẫn bị chặn.
- Trang wiki nên cập nhật: `wiki/cong-nghe/` (API bàn, quy tắc tên bàn) — sẽ do `/sora-new-features` xử lý.
- Trạng thái kiểm thử: clippy sạch, unit test 6/6; test tích hợp `tests/tables.rs` đã viết nhưng chưa chạy được trong phiên (xem evidence/test-summary.txt).
