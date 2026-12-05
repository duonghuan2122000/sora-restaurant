# Đặc tả tính năng: Layout khách theo prototype

**Mã PBI**: N-16
**Hạng mục lộ trình**: N-16
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Khách quét QR tại bàn dùng điện thoại để xem menu và gọi món. Hạng mục này dựng khung giao diện chung cho mọi màn hình khách (`/m/...`) theo màn hình điện thoại trong prototype: đầu trang (thương hiệu, chi nhánh/bàn, nút đổi sáng/tối), vùng nội dung cuộn được, và thanh dưới cố định để đặt nút hành động chính (ví dụ xem giỏ). Đây là khung nền; các màn hình menu, giỏ, theo dõi đơn sẽ đặt nội dung vào khung này ở các hạng mục sau.

## Kịch bản & luồng người dùng

### Luồng chính

Khách mở đường dẫn khách trên điện thoại: thấy đầu trang cố định phía trên với tên thương hiệu và dòng phụ (chi nhánh · bàn), vùng nội dung ở giữa cuộn mượt, thanh dưới cố định phía dưới. Trên màn hình lớn hơn, khung khách được giới hạn bề rộng và căn giữa như màn hình điện thoại.

### Kịch bản chấp nhận

1. **Given** màn hình rộng 390 px **When** khách mở `/m` **Then** đầu trang, vùng nội dung, thanh dưới hiển thị đủ, không cuộn ngang, không phần tử nào bị cắt.
2. **Given** nội dung dài hơn màn hình **When** khách cuộn **Then** đầu trang và thanh dưới vẫn cố định, chỉ vùng nội dung cuộn, và nội dung cuối không bị thanh dưới che.
3. **Given** màn hình 820 px hoặc 1280 px **When** mở `/m` **Then** khung khách giới hạn bề rộng (khoảng 420 px) và căn giữa.
4. **Given** khách bấm nút đổi sáng/tối ở đầu trang **When** chọn chế độ **Then** giao diện đổi ngay và được giữ ở lần mở sau.
5. **Given** thiết bị có tai thỏ/thanh cử chỉ **When** hiển thị thanh dưới **Then** có đệm an toàn, nút không bị che.
6. **Given** màn hình chưa cung cấp tên chi nhánh/bàn **When** hiển thị đầu trang **Then** chỉ hiện tên thương hiệu, không để dòng trống.

### Trường hợp biên

- Tên chi nhánh/bàn rất dài thì cắt bằng dấu "…", không làm vỡ đầu trang.
- Màn hình không cần thanh dưới thì ẩn được, vùng nội dung tự chiếm chỗ.
- Nội dung ngắn thì thanh dưới vẫn nằm sát đáy màn hình.
- Chế độ tối hiển thị đủ tương phản.

## Yêu cầu chức năng

- **FR-001**: Mọi đường dẫn khách (`/m/...`) PHẢI dùng chung một khung gồm đầu trang, vùng nội dung và thanh dưới.
- **FR-002**: Đầu trang PHẢI hiện logo + tên thương hiệu, dòng phụ tùy chọn (chi nhánh · bàn) và điều khiển đổi sáng/tối.
- **FR-003**: Đầu trang và thanh dưới PHẢI cố định; chỉ vùng nội dung cuộn.
- **FR-004**: Thanh dưới PHẢI cho phép màn hình con đặt nội dung/nút tùy ý và ẩn được khi không cần.
- **FR-005**: Vùng nội dung PHẢI nhận nội dung của từng màn hình con theo đường dẫn.
- **FR-006**: Khung PHẢI hiển thị tốt ở 390 px; ở màn hình lớn PHẢI giới hạn bề rộng và căn giữa.
- **FR-007**: Thanh dưới PHẢI tính đệm vùng an toàn của thiết bị.
- **FR-008**: Màu, bo góc, khoảng cách PHẢI theo phong cách prototype ở cả chế độ sáng và tối.
- **FR-009**: Trang tạm hiện có của `/m` PHẢI dùng khung này để kiểm chứng.

## Tiêu chí thành công

- **SC-001**: Ở 390 px không có cuộn ngang và không phần tử nào bị cắt trên khung khách.
- **SC-002**: Khi cuộn, đầu trang và thanh dưới giữ vị trí trong 100% lần thử; nội dung cuối đọc được đầy đủ.
- **SC-003**: Khung hiển thị đúng ở 390, 820 và 1280 px ở cả sáng và tối (có ảnh chụp bằng chứng).
- **SC-004**: Một màn hình khách mới chỉ cần khai báo nội dung mà không phải tự dựng đầu/chân trang.

## Giả định

- Dữ liệu chi nhánh/bàn thật (F-03) chưa có; khung nhận tên chi nhánh/bàn từ màn hình con, trang tạm dùng giá trị mẫu.
- Thanh dưới là vùng chứa; nút giỏ/xem đơn cụ thể làm ở các hạng mục F/G sau.
- Không có thanh điều hướng nhiều tab cho khách (prototype dùng nút hành động ở chân màn hình).
- Dùng lại điều khiển sáng/tối của N-15.

## Ngoài phạm vi

- Menu, giỏ, gọi món, trang lỗi QR, khởi tạo phiên (F-02/F-03 trở đi).
- Layout quản trị (N-17) và KDS (N-18).
