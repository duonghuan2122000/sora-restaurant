# Kế hoạch triển khai: P-07

File thêm/sửa:
- `app/be/src/http/handlers/own_items.rs`: `OwnItem` thêm `edit_pending`; `load()` tính `edit_pending`/`reject_reason` qua dòng `item_approvals` mới nhất (`decision`) thay vì chỉ dựa `approval_status`; `update()` rẽ nhánh — món Đã duyệt thì validate rồi chỉ `INSERT item_approvals` (không sửa `menu_items`), món Nháp/Từ chối giữ nguyên ghi đè trực tiếp; `decide()` (approve/reject) thêm nhánh `edit_mode` (Đã duyệt + đang có đề xuất): áp giá trị đề xuất vào `menu_items` khi duyệt, không đổi `approval_status`; thêm `update_status()` đổi riêng cột `status`, không qua kiểm duyệt.
- `app/be/src/routes/web.rs`: thêm route `PATCH /branches/{branch}/own-items/{id}/status` (nhóm Owner/Manager + `require_branch` + `bump_menu_cache`).
- `app/be/tests/own_items.rs`: sửa test cũ (đoạn đánh dấu "(P-07)" đang mong đợi 409) thành luồng đề xuất mới; thêm test duyệt/từ chối đề xuất và test báo hết không cần duyệt.
- `docs/nghiep-vu.md` mục 4.7: cập nhật đoạn P-02/P-04 để mô tả rõ cơ chế P-07.

Quyết định kỹ thuật chính:
- Không thêm cột/bảng mới: dùng `item_approvals.decision IS NULL` trên dòng mới nhất làm cờ "đang có đề xuất chờ duyệt" khi `approval_status = 'approved'` (bảng này đã có comment từ P-01 dành cho đúng use-case này).
- `reject_reason` trả về dựa theo quyết định của dòng `item_approvals` mới nhất (`decision = 'rejected'`) thay vì chỉ theo `approval_status`, để hiển thị lý do từ chối cả khi món vẫn đang "Đã duyệt" (bị từ chối đề xuất sửa, không phải bị từ chối món).
- Báo hết/mở bán lại tách hẳn khỏi `update()` bằng endpoint `PATCH .../status` riêng (giống `menu_item_status::update` của menu chung), để không bị chặn bởi luật "đang có đề xuất chờ duyệt".

Rủi ro / quy tắc nghiệp vụ liên quan:
- BR liên quan mục 4.7 docs/nghiep-vu.md: "Sửa tên, giá, ảnh, mô tả của món đã duyệt cũng phải duyệt lại; trong lúc chờ, khách vẫn thấy bản đã duyệt."
- Giữ nguyên lưu ý từ P-06: món đang chờ duyệt lại đề xuất sửa PHẢI giữ `approval_status = 'approved'` để khách vẫn thấy menu.
