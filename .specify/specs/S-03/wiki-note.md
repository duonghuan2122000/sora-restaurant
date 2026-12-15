# S-03 — ghi chú wiki
- Đã làm: `PATCH /branches/{branch}/order-batches/{id}` sửa lượt chờ xác nhận (vai trò SERVICE, đúng chi nhánh).
- Code: `app/be/src/http/handlers/service_batches.rs::update`, route trong `routes/web.rs`, test `app/be/tests/service_batches.rs`.
- Body: `{note?, items?: [{id, qty?, note?}]}`; qty chỉ giảm, 0 = xóa dòng món; không được bỏ hết món (422 `items`).
- Lỗi: 404, 409 `batch_not_pending` / `session_closed`, 422 (`items`, `items.N`, `note`).
- Quyết định: món chờ chưa xác nhận nên xóa hẳn dòng (chưa cần nhật ký/hủy); line_total tính lại từ unit_price_snapshot.
- Trang wiki nên cập nhật: nghiệp vụ lượt gọi / API làn S.
