# Đặc tả tính năng: Lịch sử đổi giá món

**Mã PBI**: Q-01
**Hạng mục lộ trình**: Q-01
**Ngày tạo**: 2026-12-07
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Khi Owner đổi giá chung của món hoặc Manager/Owner đổi giá riêng của món tại một chi nhánh, hệ thống phải ghi lại một bản ghi lịch sử (thời điểm, người sửa, giá cũ → giá mới) để sau này có thể xem lại (phục vụ Q-02). Hạng mục này chỉ làm phần lưu trữ dữ liệu: bảng `price_history` và việc ghi bản ghi mỗi khi giá chung hoặc giá chi nhánh thay đổi.

## Kịch bản & luồng người dùng

### Luồng chính
- Given Owner đang sửa giá chung của một món đã có giá cũ,
  When Owner lưu giá mới,
  Then hệ thống lưu một bản ghi lịch sử với `item_id`, `branch_id = null`, giá cũ, giá mới, người sửa, thời điểm.
- Given Manager (hoặc Owner) đang sửa giá riêng của một món tại một chi nhánh,
  When họ lưu giá chi nhánh mới (kể cả lần đầu đặt giá riêng),
  Then hệ thống lưu một bản ghi lịch sử với `item_id`, `branch_id` của chi nhánh đó, giá cũ, giá mới, người sửa, thời điểm.

### Kịch bản chấp nhận
1. Đổi giá chung từ 50.000 sang 55.000 → có 1 bản ghi `price_history` mới với `branch_id = null`, `old_price = 50000`, `new_price = 55000`.
2. Đổi giá riêng chi nhánh từ 60.000 sang 58.000 → có 1 bản ghi `price_history` mới với `branch_id` đúng chi nhánh đó.
3. Chi nhánh "Trở về giá chung" (xoá giá riêng) → có 1 bản ghi lịch sử ghi nhận giá riêng cũ → giá chung hiện tại (coi là một lần đổi giá về `null`/giá chung), để lịch sử không bị mất dấu.
4. Tạo món mới kèm giá chung lần đầu → không ghi lịch sử (không có giá cũ để so sánh).

### Trường hợp biên
- Lưu giá mới nhưng giá không đổi (gửi lại giá cũ) → không tạo bản ghi lịch sử mới (tránh rác dữ liệu).
- Xoá món (xoá mềm) → không xoá các bản ghi `price_history` liên quan (giữ lịch sử).

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI có nơi lưu trữ lịch sử giá gồm: món, chi nhánh (rỗng nếu là giá chung), giá cũ, giá mới, người sửa, thời điểm sửa.
- **FR-002**: Hệ thống PHẢI tự động ghi một bản ghi lịch sử mỗi khi giá chung của món được đổi thành giá khác với giá hiện tại.
- **FR-003**: Hệ thống PHẢI tự động ghi một bản ghi lịch sử mỗi khi giá riêng của món tại một chi nhánh được đặt mới hoặc đổi thành giá khác với giá riêng hiện tại.
- **FR-004**: Hệ thống PHẢI ghi một bản ghi lịch sử khi chi nhánh "trở về giá chung" (gỡ giá riêng), coi giá chung hiện tại là giá mới.
- **FR-005**: Hệ thống KHÔNG được ghi bản ghi lịch sử khi giá gửi lên giống giá hiện tại.
- **FR-006**: Hệ thống KHÔNG được ghi bản ghi lịch sử khi món vừa được tạo mới (chưa có giá cũ để so sánh).

## Tiêu chí thành công

- **SC-001**: 100% lượt đổi giá chung và giá riêng làm thay đổi giá trị đều có đúng 1 bản ghi lịch sử tương ứng.
- **SC-002**: Không có bản ghi lịch sử bị tạo thừa khi giá gửi lên không đổi hoặc khi món mới được tạo.
- **SC-003**: Lịch sử giá vẫn còn nguyên vẹn sau khi món hoặc giá riêng bị xoá/gỡ.

## Thực thể chính

- **price_history**: `id`, `item_id` (món), `branch_id` (null = giá chung, có giá trị = giá riêng chi nhánh), `old_price`, `new_price`, `changed_by` (người sửa), `changed_at` (thời điểm).

## Giả định

- Việc ghi lịch sử xảy ra ở cùng chỗ (server) đang xử lý đổi giá chung (C-04) và đổi giá riêng (E-03) hiện có — hạng mục này không đổi hành vi API đổi giá, chỉ thêm bước ghi lịch sử.
- Giá đều là số nguyên VNĐ, so sánh bằng (==) để xác định "có đổi" hay không.
- Chưa cần API đọc lịch sử ở hạng mục này (sẽ làm ở Q-02); chỉ cần dữ liệu được ghi đúng và có thể truy vấn được bằng Eloquent/DB trực tiếp.

## Ngoài phạm vi

- API/màn hình xem lịch sử giá cho người dùng cuối (thuộc Q-02).
- Sửa giá hàng loạt (Q-05).
- Ghi lịch sử cho các thay đổi khác của món (tên, mô tả, ảnh...) — chỉ áp dụng cho giá.
