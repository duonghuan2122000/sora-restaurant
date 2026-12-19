# Kế hoạch: P-02 (chế độ gọn, 1 làn BE)

- `app/be/src/http/handlers/own_items.rs` (mới): `GET|POST /branches/{branch}/own-items`, `PUT /branches/{branch}/own-items/{id}`, `POST /branches/{branch}/own-items/{id}/submit`.
- `routes/web.rs`: nhóm MANAGEMENT + `require_branch` (cần session/CSRF nên không đặt ở `routes/api/approvals.rs`).
- Tái dùng `merge()` của `handlers/menu_items.rs` để kiểm dữ liệu; `name_taken` nhận thêm phạm vi chi nhánh.
- Sửa/gửi trong transaction, khóa dòng `FOR UPDATE`; gửi duyệt ghi `item_approvals` (`proposed` JSON).
- Chống lộ (BR nghiệp vụ 4.7): `services/effective_menu.rs` và báo cáo top món chỉ lấy món riêng `approved`. Giỏ/gửi đơn dùng menu hiệu lực nên được chặn theo.
- Test: `tests/own_items.rs`.
