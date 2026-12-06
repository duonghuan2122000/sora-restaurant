# Đặc tả: E-05 — API trạng thái Tạm hết theo chi nhánh

**Mã PBI**: E-05
**Hạng mục lộ trình**: E-05
**Phạm vi**: BE · 2 giờ · phụ thuộc E-01 (đã xong)

- `GET /branches/{branch}/sold-out`: liệt kê món chung đang Tạm hết tại chi nhánh.
- `PUT /branches/{branch}/sold-out/{item}` body `{ "sold_out": bool }`: bật/tắt Tạm hết, ghi nhật ký `branch_item.sold_out`.
- Quyền: Owner, Manager, Staff, Kitchen; chỉ chi nhánh được giao (nghiệp vụ mục 2, 4.4).
- Lỗi: 422 khi `sold_out` không phải bool; 404 khi món không tồn tại/không phải món chung; 403 khi sai chi nhánh.
- Tách biệt với `enabled` (E-01): không đổi `enabled`. Không có [CẦN LÀM RÕ].
