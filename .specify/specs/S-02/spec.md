# Spec S-02: Màn lượt gọi chờ xác nhận

**Mã PBI**: S-02
**Hạng mục lộ trình**: S-02 (FE, 3 giờ, phụ thuộc S-01 (hđ), N-17)

## Yêu cầu
- Route `/admin/orders` (mục nav "Đơn chờ xác nhận" đã có): liệt kê lượt gọi chờ xác nhận của chi nhánh hiện tại (`GET /branches/{b}/order-batches/pending`), cũ nhất trước.
- Mỗi lượt: bàn, nguồn, ghi chú, danh sách món (tên, SL, ghi chú).
- Nút "Xác nhận" → `POST .../{id}/confirm`; thành công thì bỏ lượt khỏi danh sách.
- 409 `batch_not_pending` (người khác đã xác nhận) hoặc `session_closed`: hiện thông báo và tải lại danh sách.
- Trạng thái: chưa chọn chi nhánh, đang tải, lỗi + thử lại, rỗng.
- Ngoài phạm vi: realtime (RT-*), từ chối/sửa lượt.
