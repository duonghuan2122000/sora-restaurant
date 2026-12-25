# Đặc tả tính năng: Test 2 nhân viên cùng thao tác một món (concurrency)

**Mã PBI**: T-04
**Hạng mục lộ trình**: T-04
**Ngày tạo**: 2026-12-25
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Thêm 1 test kiểm chứng tình huống hai nhân viên cùng bấm hủy một `order_item` đang Chờ xác nhận gần như đồng thời (API `POST /branches/{branch}/order-items/{id}/cancel`, S-05). Yêu cầu: chỉ một request thành công (200), request còn lại nhận lỗi rõ ràng (409 `item_not_cancellable`), và sau cùng không có dữ liệu mâu thuẫn — đúng 1 trạng thái hủy cuối cùng, đúng 1 dòng nhật ký (`audit_logs`) cho hành động hủy.

Handler `cancel` (`app/be/src/http/handlers/service_batches.rs`) đã dùng `SELECT ... FOR UPDATE` trong transaction để khóa dòng, nên về lý thuyết race condition đã được chặn ở tầng DB; hạng mục này bổ sung test để xác nhận hành vi đó bằng bằng chứng tự động thay vì suy luận.

## Kịch bản & luồng người dùng

### Kịch bản chấp nhận

1. Hai người dùng (staff + manager, cùng chi nhánh) gửi gần như đồng thời (`tokio::join!`) 2 request hủy cùng `order_item_id` đang `pending`.
2. Đúng 1 response trả `200` (`status: cancelled`), response còn lại trả `409` `item_not_cancellable`.
3. Sau khi cả hai request hoàn tất: `order_items.status` của món đó là `cancelled` (đúng 1 trạng thái cuối), và `audit_logs` chỉ có đúng 1 dòng `action = 'order_item.cancel'` cho `entity_id` đó.

## Phạm vi

- Chỉ thêm test case, không sửa logic nghiệp vụ (handler S-05 đã đúng hành vi, test xác nhận lại).
- Chạy bằng `cargo test`, KHÔNG dùng `agent-browser` — race condition cần độ chính xác thời gian mà trình duyệt không đảm bảo.
- Phải làm xong dưới 4 giờ.

## Giả định/phụ thuộc

- Phụ thuộc S-05 (API hủy món) đã `✅`.
- Dùng lại fixture/helper có sẵn trong `app/be/tests/service_batches.rs` (`fixture`, `login`, `first_item`, `cancel`).
