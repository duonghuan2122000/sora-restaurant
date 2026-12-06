# Ghi chú cho wiki: E-05

- Đã làm: API Tạm hết theo chi nhánh (BE): `GET /branches/{branch}/sold-out`, `PUT /branches/{branch}/sold-out/{item}`.
- File chính: `app/be/src/http/handlers/branch_item_sold_out.rs`, migration `2026_12_06_000050_alter_branch_item_overrides_add_sold_out.rs`, `app/be/src/routes/web.rs`, `app/be/tests/branch_item_sold_out.rs`.
- Quyết định: cột `sold_out` trên `branch_item_overrides` (không dùng `status`), độc lập với `enabled`. Docs mục 8 đã sửa.
- Quyền: Owner, Manager, Staff, Kitchen trong chi nhánh được giao; audit `branch_item.sold_out`.
- Trang wiki nên cập nhật: nghiep-vu (báo hết món), cong-nghe (mô hình dữ liệu), lo-trinh (E-05).
- Còn lại: E-10 dùng `sold_out` trong menu hiệu lực; test chưa chạy được ở môi trường không có MySQL.
