# Đặc tả tính năng: QR chung chi nhánh (chỉ xem menu)

**Mã PBI**: D-09
**Hạng mục lộ trình**: D-09
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Chủ chuỗi/quản lý chi nhánh có thể in một mã QR chung (không gắn bàn) để dán cửa ra vào hoặc standee của chi nhánh. Khách quét mã được xem thực đơn của đúng chi nhánh đó (giá, tình trạng món, ảnh, khung giờ bán) ở chế độ **chỉ xem**: không có giỏ hàng, không gọi món, không gọi nhân viên và không tạo phiên bàn.

Nguồn nghiệp vụ: `docs/nghiep-vu.md` mục 3 (Xem thực đơn), mục 5 (QR chung của chi nhánh), BR-07, BR-08, BR-15.

## Kịch bản & luồng người dùng

### Luồng chính

- **Given** chủ quán/quản lý đang ở chi nhánh có mã hợp lệ, **When** họ tải QR chung của chi nhánh, **Then** nhận được ảnh QR (PNG/SVG) chứa đường dẫn mở thực đơn chỉ xem của chi nhánh đó.
- **Given** khách quét QR chung, **When** trang mở ra, **Then** khách thấy thực đơn của chi nhánh (tên chi nhánh, danh mục, món kèm giá/ảnh/mô tả/nhãn) nhưng không thấy nút gọi món, không có giỏ hàng, không có nút gọi nhân viên; bấm vào món không mở bảng thêm vào giỏ.
- **Given** chi nhánh đang tạm đóng, **When** khách quét QR chung, **Then** trang hiện thông báo thân thiện "Quán đang tạm nghỉ" và không hiện thực đơn.
- **Given** mã chi nhánh trên QR không tồn tại, **When** khách mở trang, **Then** trang hiện thông báo thân thiện "Mã QR không còn hiệu lực" kèm nút thử lại.
- **Given** khách mất mạng khi mở QR chung, **When** trang tải thất bại, **Then** hiện thông báo kiểm tra kết nối và nút "Thử lại".

### Kịch bản chấp nhận

1. **Given** chi nhánh hoạt động và có món đang bán, **When** khách mở QR chung, **Then** màn hình hiện đầu trang có tên chi nhánh, ô tìm món, thanh danh mục và danh sách món của chi nhánh; **không** có phần tử gọi món/giỏ hàng/gọi nhân viên.
2. **Given** khách đang xem QR chung, **When** bấm vào một món, **Then** không có hành động thêm vào giỏ hay mở bảng tùy chọn.
3. **Given** món tạm hết, **When** khách xem menu chỉ xem, **Then** món vẫn hiện (mờ) kèm nhãn "Tạm hết"; món ẩn không hiện.
4. **Given** món ngoài khung giờ bán, **When** khách xem menu chỉ xem, **Then** món hiện kèm nhãn "Bán từ <giờ>" (BR-08).
5. **Given** chi nhánh tạm đóng, **When** khách mở QR chung, **Then** hiện trang "Quán đang tạm nghỉ" (như luồng báo lỗi QR của F-03).
6. **Given** chủ quán/quản lý có quyền trên chi nhánh đang chọn, **When** họ tải QR chung ở màn bàn, **Then** nhận được file PNG hoặc SVG tên `qr-chi-nhanh.<đuôi>`.
7. **Given** khách quét QR chung, **When** trang mở thành công, **Then** không có phiên bàn mới nào được tạo và không ảnh hưởng tới các phiên bàn đang mở.

### Trường hợp biên

- Chi nhánh chưa có món nào → vẫn mở trang, hiện thông báo không có món phù hợp.
- Mã chi nhánh chứa ký tự cần mã hóa URL → đường dẫn vẫn mở đúng chi nhánh.
- Khách đang mở QR chung rồi quét tiếp QR tại bàn → vào phiên bàn bình thường; chế độ chỉ xem chỉ áp dụng cho trang QR chung.
- Khách tải lại trang QR chung → vẫn ở chế độ chỉ xem, không tạo phiên.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cung cấp một đường dẫn công khai cho thực đơn chỉ xem của từng chi nhánh, xác định chi nhánh bằng mã chi nhánh.
- **FR-002**: Trang QR chung PHẢI hiển thị thực đơn hiệu lực của đúng chi nhánh đó (món chung bật tại chi nhánh + món riêng của chi nhánh, giá và tình trạng hết món của chi nhánh, bỏ món ẩn/xóa).
- **FR-003**: Trang QR chung TUYỆT ĐỐI không có nút/lối vào gọi món, giỏ hàng, thanh toán hay gọi nhân viên; bấm vào món không mở bảng tùy chọn/thêm vào giỏ.
- **FR-004**: Hệ thống PHẢI từ chối hiển thị thực đơn khi chi nhánh đang tạm đóng/không hoạt động và hiện trang thân thiện "Quán đang tạm nghỉ".
- **FR-005**: Mã chi nhánh không tồn tại PHẢI trả trang thân thiện "Mã QR không còn hiệu lực", không lộ chi tiết kỹ thuật.
- **FR-006**: Mất mạng/khoá máy chủ PHẢI hiện thông báo dễ hiểu và cho phép thử lại.
- **FR-007**: Mở QR chung KHÔNG được tạo phiên bàn, KHÔNG ghi nhận gọi món hay thay đổi dữ liệu vận hành.
- **FR-008**: Ở màn quản lý bàn của chi nhánh đang chọn, chủ quán/quản lý PHẢI tải được QR chung dạng PNG và SVG; tên file `qr-chi-nhanh.png` / `qr-chi-nhanh.svg`.
- **FR-009**: Hệ thống PHẢI hiển thị đúng nhãn tình trạng món (Tạm hết, Bán từ <giờ>) và hỗ trợ tìm món bỏ dấu như menu khách hiện có.

## Tiêu chí thành công

- **SC-001**: 100% màn hình QR chung không có bất kỳ phần tử nào cho phép gọi món, mở giỏ hàng hoặc gọi nhân viên.
- **SC-002**: Chủ quán/quản lý tải được QR chung PNG và SVG trong dưới 5 giây với chi nhánh có tối đa 50 món.
- **SC-003**: Khách mở được thực đơn chỉ xem của chi nhánh đúng món/giá/tình trạng trong dưới 2 giây ở mạng bình thường.
- **SC-004**: Không tạo thêm bản ghi phiên bàn nào khi khách mở QR chung.

## Giả định

- Đường dẫn QR chung là `/m/b/<mã-chi-nhánh>` (không có token bàn); khác với QR bàn hiện có (`/m/<mã-chi-nhánh>/<token-bàn>`), không trùng các đường dẫn `/m/cart`, `/m/confirm`, `/m/orders`, `/m/t/<token>`.
- Mã QR chung chỉ mã hóa mã chi nhánh (thực đơn là thông tin công khai, dán công khai ở cửa); không cần token bí mật vì không gọi món hay tạo phiên.
- Nút tải QR chung đặt trên màn quản lý bàn (`/admin/tables`) — nơi đã có các thao tác QR bàn, standee — và dùng chi nhánh đang chọn.
- Dữ liệu menu chỉ xem lấy từ API công khai theo mã chi nhánh (không cần phiên bàn); chưa cập nhật thời gian thực (thuộc RT-08).
- Thông báo lỗi dùng lại cùng mã lỗi/nội dung tinh thần của F-03 (`branch_unavailable`).
- Chưa có quyền riêng cho QR chung: mọi người đều tải được QR công khai, nút hiển thị theo chi nhánh đang chọn.

## Ngoài phạm vi

- Cập nhật menu thời gian thực khi hết món/đổi giá (RT-08).
- Đặt món, giỏ hàng, gọi nhân viên từ QR chung.
- In PDF standee cho QR chung (D-08), đổi/thu hồi QR chung (mã chi nhánh không đổi).
- Nối API menu thật cho QR tại bàn (luồng F hiện dùng dữ liệu giả ở FE, ngoài hạng mục này).
