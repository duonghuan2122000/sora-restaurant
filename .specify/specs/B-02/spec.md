# Đặc tả tính năng: Màn thông tin thương hiệu

**Mã PBI**: B-02
**Hạng mục lộ trình**: B-02
**Ngày tạo**: 2026-12-05
**Trạng thái**: Đã duyệt (tự chọn các điểm làm rõ, xem Giả định)

## Mô tả tổng quan

Chủ chuỗi (Owner) cần một màn trong trang quản trị để xem và sửa thông tin thương hiệu dùng chung cho mọi chi nhánh: tên, màu chủ đạo, logo, ảnh bìa. Màn này dùng dữ liệu của API thương hiệu (B-01) và việc tải ảnh (N-23). Chỉ phần giao diện (FE).

## Kịch bản & luồng người dùng

### Luồng chính
- Owner vào mục "Thương hiệu" trong trang quản trị → thấy form với giá trị đang lưu (tên, màu, logo, ảnh bìa) kèm bản xem trước.
- Owner sửa tên/màu, tải logo và ảnh bìa mới (hoặc xóa) → bấm Lưu → thấy thông báo thành công; tải lại trang vẫn thấy giá trị mới.

### Kịch bản chấp nhận
1. Owner mở màn → form hiện đúng 4 giá trị đang lưu; chưa có dữ liệu thì các ô trống.
2. Owner đổi tên và màu, bấm Lưu → báo "Đã lưu", dữ liệu mới được hiển thị.
3. Owner tải logo / ảnh bìa lên (JPG/PNG/WebP, ≤ 5 MB) → thấy ảnh xem trước; Lưu thì đường dẫn ảnh được ghi nhận.
4. Owner xóa logo hoặc ảnh bìa rồi Lưu → ảnh trở về trống.
5. Owner để tên rỗng, tên quá 100 ký tự hoặc màu sai dạng `#RRGGBB` → thấy lỗi tiếng Việt ngay dưới ô sai, dữ liệu cũ giữ nguyên.
6. Máy chủ trả lỗi theo trường → lỗi hiện dưới đúng ô.
7. Người không phải Owner không thấy mục này trong menu quản trị và bị chuyển đi khi mở trực tiếp.
8. Mất mạng khi tải hoặc lưu → thông báo lỗi tiếng Việt, cho phép thử lại, không mất nội dung đang nhập.

### Trường hợp biên
- Chưa có bản ghi thương hiệu: form trống, Owner lưu lần đầu được.
- Chưa sửa gì thì nút Lưu bị khóa; đang lưu thì khóa để tránh bấm đúp.
- Dùng tốt ở màn hình điện thoại, iPad, laptop; hỗ trợ giao diện sáng/tối.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI có màn quản trị thương hiệu, truy cập từ menu quản trị, hiển thị tên, màu chủ đạo, logo, ảnh bìa đang lưu.
- **FR-002**: Chỉ Owner thấy và vào được màn này; vai trò khác không thấy mục menu và bị chuyển đi khi mở trực tiếp.
- **FR-003**: Owner PHẢI sửa được tên (bắt buộc, ≤ 100 ký tự) và màu chủ đạo (dạng `#RRGGBB`, có thể để trống), có ô chọn màu và ô nhập mã màu đồng bộ nhau.
- **FR-004**: Owner PHẢI tải lên, xem trước, thay và xóa được logo và ảnh bìa.
- **FR-005**: Hệ thống PHẢI kiểm tra dữ liệu trước khi gửi và hiển thị lỗi tiếng Việt dưới đúng ô, kể cả lỗi do máy chủ trả về.
- **FR-006**: Hệ thống PHẢI hiển thị bản xem trước thương hiệu (logo, ảnh bìa, tên, màu) phản ánh giá trị đang nhập.
- **FR-007**: Sau khi lưu thành công PHẢI báo thành công; lưu thất bại giữ nguyên nội dung đang nhập.

## Tiêu chí thành công

- **SC-001**: Owner hoàn tất đổi tên + màu và lưu trong dưới 1 phút, không cần hướng dẫn.
- **SC-002**: 100% giá trị sai (tên rỗng/quá dài, màu sai) bị chặn với thông báo tiếng Việt chỉ rõ ô sai.
- **SC-003**: Sau khi lưu, tải lại màn thấy đúng giá trị vừa lưu.
- **SC-004**: Màn dùng được không cuộn ngang ở 390 px, 820 px và ≥ 1280 px.

## Thực thể chính

- Thương hiệu: tên, logo, ảnh bìa, màu chủ đạo (1 bản ghi duy nhất, do B-01 cung cấp).

## Giả định

- [Tự chọn] Mục menu "Thương hiệu" chỉ hiện cho Owner; phân quyền thật vẫn do máy chủ bảo đảm.
- [Tự chọn] Lưu gửi cả 4 trường một lần (khớp cách lưu thay toàn bộ của B-01).
- [Tự chọn] Màu để trống được phép (theo B-01); không có màu mặc định ép buộc.
- Việc tải ảnh dùng thành phần có sẵn của N-23.

## Ngoài phạm vi

- API thương hiệu (B-01), áp màu thương hiệu lên trang khách, thông tin chi nhánh, lịch sử thay đổi.
