# Đặc tả: E-03 — API giá riêng + "Trở về giá chung"

**Mã PBI**: E-03
**Hạng mục lộ trình**: E-03
**Phạm vi**: BE · 2 giờ · phụ thuộc E-01, N-10 (đã xong)

- `GET /branches/{branch}/item-prices`: liệt kê món đang dùng giá riêng tại chi nhánh (kèm giá chung).
- `PUT /branches/{branch}/item-prices/{item}` body `{ "price": int }`: đặt giá riêng (làm tròn theo bước giá như giá chung), ghi nhật ký `branch_item.price`.
- `DELETE /branches/{branch}/item-prices/{item}`: Trở về giá chung (`price = NULL`), ghi nhật ký.
- Quyền: Owner mọi chi nhánh, Manager chi nhánh được giao (nghiệp vụ mục 4.4, BR-13).
- Lỗi: 422 giá không hợp lệ; 404 món không tồn tại/không phải món chung; 403 sai chi nhánh hoặc vai trò staff/kitchen.
- Không đụng giá chung; việc tính giá hiệu lực ở menu thuộc E-10. Không có [CẦN LÀM RÕ].
