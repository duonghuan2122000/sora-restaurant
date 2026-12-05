# Đặc tả tính năng: Nén ảnh về WebP ≤ 300 KB, cắt vuông

**Mã PBI**: N-22
**Hạng mục lộ trình**: N-22
**Ngày tạo**: 2026-12-05
**Trạng thái**: Đã chốt

## Mô tả tổng quan

Ảnh logo, ảnh bìa, ảnh món sau khi tải lên và được xác nhận (N-21) phải được hệ thống tự chuẩn hóa: cắt thành hình vuông (lấy phần giữa), nén về định dạng WebP và dung lượng không quá 300 KB, để menu tải nhanh trên điện thoại khách. Người dùng không phải tự xử lý ảnh trước khi tải.

## Kịch bản & luồng người dùng

### Luồng chính
1. Người dùng tải ảnh JPG/PNG/WebP (≤ 5 MB) và gửi xác nhận như N-21.
2. Hệ thống kiểm tra ảnh hợp lệ, cắt vuông phần giữa, nén WebP ≤ 300 KB.
3. Hệ thống trả về đường dẫn ảnh đã xử lý (đuôi `.webp`); ảnh gốc không còn được giữ.

### Kịch bản chấp nhận
1. Ảnh mẫu lớn (ví dụ 4000×3000 JPG ~ 4 MB): kết quả là WebP hình vuông, ≤ 300 KB.
2. Ảnh PNG chữ nhật: kết quả vuông, đúng định dạng WebP, đường dẫn đổi đuôi thành `.webp`, ảnh gốc bị xóa.
3. Ảnh đã là WebP vuông ≤ 300 KB: giữ nguyên, không nén lại (không giảm chất lượng thêm).
4. Ảnh có nội dung đúng loại nhưng hỏng (không giải mã được): bị từ chối và xóa khỏi kho.
5. Xác nhận lại cùng ảnh WebP đã xử lý: kết quả như nhau, không lỗi.

### Trường hợp biên
- Ảnh rất nhỏ (ví dụ 100×60): cắt vuông theo cạnh ngắn, không phóng to.
- Ảnh có cạnh rất lớn: thu nhỏ về cạnh tối đa cố định trước khi nén.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cắt ảnh thành hình vuông lấy phần giữa theo cạnh ngắn.
- **FR-002**: Hệ thống PHẢI thu nhỏ ảnh có cạnh vượt 1200 px về 1200 px; không phóng to ảnh nhỏ hơn.
- **FR-003**: Hệ thống PHẢI xuất ảnh định dạng WebP có dung lượng ≤ 300 KB (307 200 byte), giảm chất lượng/kích thước dần cho tới khi đạt.
- **FR-004**: Ảnh xử lý xong PHẢI lưu với đuôi `.webp`; ảnh gốc khác định dạng PHẢI bị xóa khỏi kho.
- **FR-005**: Ảnh WebP đã vuông và ≤ 300 KB PHẢI được giữ nguyên.
- **FR-006**: Ảnh không giải mã được PHẢI bị từ chối (422) và xóa khỏi kho.

## Tiêu chí thành công

- **SC-001**: 100% ảnh hợp lệ sau xác nhận là WebP vuông ≤ 300 KB.
- **SC-002**: Không còn ảnh gốc khác định dạng trong kho sau khi xác nhận thành công.
- **SC-003**: Ảnh mẫu 4000×3000 được xử lý trong vài giây.

## Giả định

- Cạnh tối đa 1200 px là đủ cho ảnh menu (hiển thị chủ yếu trên điện thoại).
- Việc nén chạy ngay trong bước xác nhận (đồng bộ), không qua hàng đợi, vì ảnh ≤ 5 MB.
- Đầu ra là đường dẫn mới `uploads/<mục đích>/<uuid>.webp`; phản hồi xác nhận trả đường dẫn này.

## Ngoài phạm vi

- Component FE (N-23), gắn ảnh vào món/thương hiệu, dọn file mồ côi, nhiều kích thước (thumbnail).
