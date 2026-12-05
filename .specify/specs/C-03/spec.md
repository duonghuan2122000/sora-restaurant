# Đặc tả tính năng: Lưu trữ món ăn của menu chung

**Mã PBI**: C-03
**Hạng mục lộ trình**: C-03
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Hệ thống cần nơi lưu trữ món ăn của menu chung để các hạng mục sau (API tạo/sửa/xem món, ghi đè theo chi nhánh, đơn hàng) dựa vào. Hạng mục này chỉ gồm phần dữ liệu và quy tắc lưu trữ phía máy chủ: món thuộc một danh mục, có giá là số tiền nguyên VNĐ, được xóa mềm để đơn cũ không mất tên/giá. Đồng thời nối việc đếm món của danh mục (C-01 đang luôn trả 0) vào dữ liệu món thật, để danh mục còn món không bị xóa. Chưa có API quản lý món, chưa có màn hình.

Nghiệp vụ: `docs/nghiep-vu.md` mục 4.2, BR-10, BR-14.

## Kịch bản & luồng người dùng

### Luồng chính

1. Món ăn được lưu gắn với đúng một danh mục, kèm giá, giá gốc tùy chọn, mô tả, nhãn, trạm chế biến, trạng thái và khung giờ bán tùy chọn.
2. Khi một món bị xóa, món chỉ bị đánh dấu đã xóa: biến mất khỏi mọi truy vấn món thông thường nhưng dữ liệu vẫn còn để lịch sử đơn tham chiếu.
3. Khi Owner xóa danh mục: nếu còn ít nhất một món chưa xóa thì bị từ chối (409 `category_not_empty`); nếu chưa có món nào hoặc mọi món đã xóa thì xóa được.

### Kịch bản chấp nhận

1. **Given** danh mục tồn tại **When** lưu một món với tên, giá nguyên, trạm, trạng thái **Then** món được lưu thuộc danh mục đó, tiền giữ nguyên là số nguyên.
2. **Given** món đã lưu **When** xóa mềm **Then** món không còn xuất hiện trong truy vấn món thông thường nhưng vẫn đọc được khi chủ động lấy cả món đã xóa.
3. **Given** danh mục có 1 món chưa xóa **When** Owner xóa danh mục **Then** nhận 409 với mã `category_not_empty`; danh mục và món giữ nguyên.
4. **Given** danh mục chỉ còn món đã xóa mềm **When** Owner xóa danh mục **Then** xóa thành công.
5. **Given** danh mục không có món **When** Owner xóa **Then** xóa thành công (hành vi C-01 giữ nguyên).
6. **Given** cơ sở dữ liệu **When** lưu món có tên trùng (không phân biệt hoa thường) với món chưa xóa cùng danh mục **Then** bị từ chối ở tầng dữ liệu; tên của món đã xóa được dùng lại.

### Trường hợp biên

- Giá và giá gốc là số nguyên không âm; giá 0 hợp lệ (món tặng kèm).
- Món thuộc danh mục đã xóa mềm vẫn đọc được (đơn cũ).
- Việc đếm món chỉ tính món chưa xóa, mọi trạng thái (kể cả Ẩn, Tạm hết).

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI lưu món gồm: danh mục (bắt buộc), tên, giá, giá gốc (tùy chọn), mô tả (tùy chọn), nhãn (tùy chọn, nhiều giá trị: Món mới, Bán chạy, Cay, Chay, Đặc biệt), trạm chế biến (Bếp/Bar/Quầy), trạng thái (Đang bán/Tạm hết/Ẩn), khung giờ bán tùy chọn (giờ bắt đầu, giờ kết thúc), thứ tự hiển thị trong danh mục.
- **FR-002**: Tiền (giá, giá gốc) PHẢI là số nguyên VNĐ không âm.
- **FR-003**: Món mới mặc định trạng thái Đang bán và thứ tự cuối trong danh mục.
- **FR-004**: Xóa món PHẢI là xóa mềm; truy vấn mặc định bỏ qua món đã xóa, và có cách lấy cả món đã xóa.
- **FR-005**: Tên món PHẢI không trùng (không phân biệt hoa thường) trong cùng danh mục giữa các món chưa xóa; tên món đã xóa dùng lại được.
- **FR-006**: Hệ thống PHẢI đếm số món chưa xóa của một danh mục từ dữ liệu món thật (thay giá trị 0 cố định).
- **FR-007**: Xóa danh mục còn món chưa xóa PHẢI bị từ chối với 409 `category_not_empty`, giữ nguyên dữ liệu; có kiểm thử tích hợp bao phủ các trường hợp có/không có món và món đã xóa mềm.

## Tiêu chí thành công

- **SC-001**: 100% trường hợp xóa danh mục còn món chưa xóa bị từ chối; 0 trường hợp mất món.
- **SC-002**: Món đã xóa mềm không xuất hiện ở truy vấn thông thường nhưng không mất dữ liệu.
- **SC-003**: Mọi giá lưu là số nguyên không âm; giá trị âm bị từ chối.
- **SC-004**: Bộ kiểm thử toàn dự án vẫn đạt sau khi thêm bảng món.

## Thực thể chính

- **Món ăn (menu_items)**: thuộc một danh mục; có giá chung, giá gốc, mô tả, nhãn, trạm chế biến, trạng thái, khung giờ bán, thứ tự, dấu xóa mềm.

## Giả định

- Quy tắc kiểm tra nghiệp vụ (độ dài tên, giá gốc > giá bán, làm tròn 1.000 đ, mô tả ≤ 300) và quyền thuộc về API C-04; hạng mục này chỉ bảo đảm ràng buộc ở tầng dữ liệu (kiểu số, không âm, tên duy nhất) và model.
- Ảnh (C-08), ghi đè chi nhánh (E-01), món riêng chi nhánh/duyệt (P-01) sẽ thêm cột/bảng ở hạng mục riêng; không đưa vào đây.
- Món chỉ thuộc menu chung ở giai đoạn này.

## Ngoài phạm vi

- API tạo/sửa/xem/lọc món, đổi trạng thái (C-04, C-05).
- Màn hình, ảnh, nhóm tùy chọn, ghi đè chi nhánh, phê duyệt, sắp thứ tự kéo thả.
