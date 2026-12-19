# S-04 — UI sửa lượt gọi

**Mã PBI**: S-04
**Hạng mục lộ trình**: S-04 (FE, 2 giờ, phụ thuộc S-02, S-03 (hđ))

## Phạm vi
Trên `/admin/orders` (PendingBatchesView), nhân viên sửa lượt gọi chờ xác nhận trước khi xác nhận: bớt số lượng món (0 = bỏ món), sửa ghi chú món, sửa ghi chú lượt.

## Hợp đồng BE (S-03)
`PATCH /branches/{b}/order-batches/{id}` body `{note?, items?: [{id, qty?, note?}]}`; qty chỉ giảm; không bỏ hết món (dùng hủy S-05); note lượt ≤ 500. 200 `{id, note, items:[{id, qty, note, line_total}]}`; 409 `batch_not_pending`/`session_closed`; 422 `items`, `items.N`, `note`.

## Yêu cầu
- Nút "Sửa" mở form sửa trong thẻ lượt; qty chỉ cho trong [0, qty gốc]; chặn lưu khi bỏ hết món hoặc ghi chú > 500 ký tự.
- Chỉ gửi phần thay đổi. Thành công → cập nhật lượt tại chỗ. 409 → báo lỗi + tải lại. 422 → hiện lỗi server.
- Ngoài phạm vi: hủy món (S-05), realtime.
