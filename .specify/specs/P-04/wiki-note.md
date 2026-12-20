# wiki-note P-04

- Đã làm: `POST /branches/{branch}/own-items/{id}/approve|reject` (chỉ Owner).
- Code: `app/be/src/http/handlers/own_items.rs`, `routes/web.rs`, `tests/own_items.rs`; `docs/nghiep-vu.md` mục 4.7.
- Quy tắc: chỉ món Chờ duyệt (409 `item_not_pending`); lý do từ chối bắt buộc ≤ 500 ký tự; duyệt kiểm lại luật món; ghi vào bản `item_approvals` mới nhất; audit `own_item.approve/reject`; xóa cache menu khách.
- Lưu ý P-05: chưa có API hàng chờ toàn chuỗi; hiện chỉ có `GET /branches/{branch}/own-items` (lọc `approval_status = pending`), cần thì thêm ở P-05.
- Lưu ý P-07: `approve` hiện chỉ xử lý món mới, chưa áp `proposed` cho bản sửa món đã duyệt.
- Trang wiki nên cập nhật: nghiệp vụ menu/đa chi nhánh, lộ trình làn P.
