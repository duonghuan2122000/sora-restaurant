# Đặc tả tính năng: Sửa race condition khi sửa giá riêng chi nhánh

**Mã PBI**: E-13
**Hạng mục lộ trình**: E-13
**Ngày tạo**: 2026-12-07
**Trạng thái**: Nháp

## Mô tả tổng quan

Khi 2 request `PUT /branches/{branch}/item-prices/{item}` chạy đồng thời cho cùng một chi nhánh + món, cả hai có thể cùng thấy "chưa tồn tại" (do `SELECT COUNT` rồi mới rẽ nhánh INSERT/UPDATE), dẫn tới cả hai cùng INSERT và vi phạm unique key `(branch_id, item_id)` → lỗi 500. Cần đổi sang một câu lệnh ghi nguyên tử để loại race condition này.

## Kịch bản & luồng người dùng

### Luồng chính
Manager/Owner sửa giá riêng một món tại một chi nhánh qua `PUT /branches/{branch}/item-prices/{item}`. Hệ thống ghi giá mới, trả về giá hiệu lực hiện tại, không lỗi dù có request khác cùng sửa giá món đó cùng lúc.

### Kịch bản chấp nhận
1. Chưa có giá riêng cho (chi nhánh, món) — gọi `update` → tạo bản ghi giá riêng, trả 200 với giá mới.
2. Đã có giá riêng — gọi `update` → cập nhật giá, trả 200 với giá mới.
3. Hai request `update` cùng branch_id + item_id gửi đồng thời (lần đầu tạo giá riêng cho cặp này) → cả hai đều trả 200 (không có request nào lỗi 500); giá riêng cuối cùng lưu trong DB khớp với giá của một trong hai request đã gửi.

### Trường hợp biên
- Request đầu tạo mới, request sau (một lúc sau) cập nhật tiếp — vẫn hoạt động như cũ (không đổi hành vi UPDATE thường).
- `DELETE` (trở về giá chung) không đổi — chỉ đổi API `update`.

## Yêu cầu chức năng

- **FR-001**: Khi sửa giá riêng của một món tại một chi nhánh, hệ thống PHẢI ghi giá mới bằng một thao tác ghi nguyên tử duy nhất (không rẽ nhánh dựa trên kết quả đọc trước đó), để loại bỏ race condition giữa kiểm tra tồn tại và ghi dữ liệu.
- **FR-002**: Khi hai yêu cầu sửa giá riêng cùng một (chi nhánh, món) được gửi đồng thời, hệ thống PHẢI xử lý thành công cả hai (không trả lỗi máy chủ 500) và lưu lại giá của yêu cầu ghi sau cùng.
- **FR-003**: Hành vi nghiệp vụ hiện có (tính giá hiệu lực, ghi nhật ký audit, ghi lịch sử đổi giá `record_price_change`) PHẢI được giữ nguyên sau khi sửa.

## Tiêu chí thành công

- **SC-001**: Gửi 2 yêu cầu sửa giá riêng đồng thời cho cùng một chi nhánh + món không còn gây lỗi 500 ở bất kỳ yêu cầu nào.
- **SC-002**: Toàn bộ hành vi sửa giá riêng hiện có (tạo mới, cập nhật, trả giá hiệu lực) hoạt động đúng như trước khi sửa.

## Giả định

- Chỉ sửa đường ghi của API sửa giá riêng (`update`), không đổi hành vi API "Trở về giá chung" (`destroy`) hay API đọc (`index`).
- Bảng `branch_item_overrides` đã có unique key `(branch_id, item_id)` (từ migration E-01) — đủ điều kiện dùng `INSERT ... ON DUPLICATE KEY UPDATE`, không cần migration mới.
- `before` (giá trước khi sửa, dùng để ghi audit/lịch sử) vẫn lấy bằng một `SELECT` trước khi ghi; chấp nhận giá trị `before` có thể không chính xác tuyệt đối trong trường hợp đua tranh hiếm gặp (ghi nhật ký là thông tin phụ, không phải nguồn sự thật về giá hiện tại).

## Ngoài phạm vi

- Không đổi API `destroy` (trở về giá chung).
- Không đổi cấu trúc bảng/migration.
- Không xử lý race condition ở các API giá khác ngoài giá riêng theo chi nhánh.
