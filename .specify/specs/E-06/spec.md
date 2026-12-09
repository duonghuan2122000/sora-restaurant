# Đặc tả: E-06 — Màn báo hết món nhanh

**Mã PBI**: E-06
**Hạng mục lộ trình**: E-06
**Phạm vi**: FE · 3 giờ · phụ thuộc E-05 (hợp đồng, đã xong)

- Màn `/admin/sold-out`: danh sách món của chi nhánh đang làm việc, mỗi dòng một công tắc lớn "Đang bán" / "Tạm hết", dùng được bằng ngón tay trên điện thoại (~390px).
- Dùng API E-05: `GET /branches/{branch}/sold-out` (món đang Tạm hết), `PUT /branches/{branch}/sold-out/{item}` `{ sold_out }`.
- Có ô tìm theo tên (bỏ dấu) để tìm món nhanh; món Tạm hết hiển thị nổi bật.
- Mọi vai trò có chi nhánh (owner, manager, staff, kitchen) đều vào được; chưa chọn chi nhánh thì nhắc chọn.
- Lỗi API giữ nguyên trạng thái cũ và báo lỗi tiếng Việt.
- Ngoài phạm vi: tùy chọn hết (E-08), tự mở bán lại (E-12). Không có [CẦN LÀM RÕ].
