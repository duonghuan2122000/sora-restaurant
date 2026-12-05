# Đặc tả tính năng: API thông tin thương hiệu

**Mã PBI**: B-01
**Hạng mục lộ trình**: B-01
**Ngày tạo**: 2026-12-05
**Trạng thái**: Đã duyệt (tự chọn các điểm làm rõ, xem Giả định)

## Mô tả tổng quan

Chuỗi quán có một bộ thông tin thương hiệu dùng chung cho mọi chi nhánh: tên, logo, ảnh bìa, màu chủ đạo. Trang khách cần đọc thông tin này mà không đăng nhập; chỉ chủ chuỗi (Owner) được sửa. Hạng mục chỉ gồm phần API (BE); màn quản trị là B-02.

## Kịch bản & luồng người dùng

### Luồng chính
- Khách (chưa đăng nhập) mở trang menu → hệ thống trả tên, logo, ảnh bìa, màu chủ đạo của thương hiệu.
- Owner đăng nhập, lưu thông tin thương hiệu mới → lần đọc sau (kể cả của khách) thấy giá trị mới.

### Kịch bản chấp nhận
1. Khách chưa đăng nhập đọc thương hiệu → thấy đủ 4 trường.
2. Owner sửa tên + màu → đọc lại thấy giá trị mới, vẫn chỉ một bản ghi thương hiệu.
3. Manager, Staff, Kitchen sửa → bị từ chối "không có quyền".
4. Khách chưa đăng nhập sửa → bị từ chối "chưa đăng nhập".
5. Owner gửi tên rỗng hoặc màu sai định dạng → bị từ chối kèm thông báo lỗi tiếng Việt theo từng trường, dữ liệu cũ giữ nguyên.
6. Owner xóa logo (gửi rỗng) → logo trở về trống.

### Trường hợp biên
- Chưa có bản ghi thương hiệu (DB mới): đọc trả các trường trống; Owner lưu lần đầu thì tạo bản ghi.
- Lưu nhiều lần liên tiếp vẫn chỉ có một bản ghi.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho mọi người, không cần đăng nhập, đọc tên, logo, ảnh bìa, màu chủ đạo của thương hiệu.
- **FR-002**: Chỉ Owner được sửa thông tin thương hiệu; vai trò khác bị từ chối (403), khách bị 401.
- **FR-003**: Tên thương hiệu bắt buộc, tối đa 100 ký tự.
- **FR-004**: Màu chủ đạo, nếu có, phải dạng mã màu `#RRGGBB`.
- **FR-005**: Logo và ảnh bìa, nếu có, là đường dẫn/URL tối đa 500 ký tự; để trống nghĩa là xóa.
- **FR-006**: Thương hiệu luôn chỉ có một bản ghi, dù lưu bao nhiêu lần.
- **FR-007**: Dữ liệu sai không làm thay đổi dữ liệu đang lưu.

## Tiêu chí thành công

- **SC-001**: 100% yêu cầu sửa của vai trò không phải Owner bị từ chối và không làm đổi dữ liệu.
- **SC-002**: Sau khi Owner lưu, lần đọc kế tiếp thấy giá trị mới ngay.
- **SC-003**: Mọi lỗi nhập liệu trả thông báo tiếng Việt chỉ rõ trường sai.

## Thực thể chính

- Thương hiệu: tên, logo, ảnh bìa, màu chủ đạo (1 bản ghi duy nhất).

## Giả định

- [Tự chọn] Lưu là thay thế toàn bộ 4 trường (không cập nhật từng phần): đơn giản, khớp màn quản trị B-02 gửi cả form.
- [Tự chọn] Đọc khi chưa có bản ghi trả 200 với các trường trống (không 404) để trang khách không vỡ.
- Việc tải ảnh lên đã có ở N-21; API này chỉ lưu đường dẫn ảnh.

## Ngoài phạm vi

- Màn quản trị (B-02), thông tin chi nhánh, tải ảnh lên, lịch sử thay đổi.
