# Đặc tả tính năng: Chọn chi nhánh làm việc

**Mã PBI**: A-06
**Hạng mục lộ trình**: A-06
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Người dùng nội bộ được giao nhiều chi nhánh phải chọn một chi nhánh để làm việc ngay sau khi đăng nhập, và có thể đổi sang chi nhánh khác bất cứ lúc nào ngay trên thanh trên. Mọi thao tác vận hành sau đó (bàn, đơn, bếp, báo cáo chi nhánh) diễn ra trong chi nhánh đang chọn. Người chỉ được giao một chi nhánh thì được chọn sẵn, không bị hỏi.

## Kịch bản & luồng người dùng

### Luồng chính

Quản lý được giao 3 chi nhánh đăng nhập thành công, thấy màn chọn chi nhánh liệt kê tên các chi nhánh được giao. Chọn một chi nhánh thì vào khu vực quản trị (hoặc trang định mở ban đầu); thanh trên hiện tên chi nhánh đang làm việc. Khi cần, bấm vào tên chi nhánh trên thanh trên, chọn chi nhánh khác và khu vực quản trị chuyển sang chi nhánh mới.

### Kịch bản chấp nhận

1. **Given** vừa đăng nhập và được giao từ 2 chi nhánh trở lên **When** đăng nhập thành công **Then** phải chọn một chi nhánh trước khi vào các trang vận hành.
2. **Given** vừa đăng nhập và chỉ được giao 1 chi nhánh **When** đăng nhập thành công **Then** chi nhánh đó được chọn sẵn, không hiện màn chọn.
3. **Given** đang ở màn chọn chi nhánh **When** chọn một chi nhánh **Then** vào trang người dùng định mở ban đầu (hoặc trang chủ quản trị/bếp) và thanh trên hiện tên chi nhánh đó.
4. **Given** đang làm việc **When** mở danh sách chi nhánh trên thanh trên và chọn chi nhánh khác **Then** chi nhánh đang làm việc đổi ngay, thanh trên cập nhật.
5. **Given** đã chọn chi nhánh **When** tải lại trang **Then** vẫn giữ chi nhánh đang chọn.
6. **Given** đã đăng xuất **When** đăng nhập lại với tài khoản được giao nhiều chi nhánh **Then** phải chọn lại chi nhánh.
7. **Given** chưa chọn chi nhánh (được giao nhiều) **When** mở thẳng một trang vận hành **Then** được chuyển tới màn chọn chi nhánh, chọn xong quay lại đúng trang đã định mở.
8. **Given** chỉ được giao 1 chi nhánh **When** xem thanh trên **Then** thấy tên chi nhánh nhưng không có thao tác đổi.

### Trường hợp biên

- Người dùng không được giao chi nhánh nào: thông báo tiếng Việt "Tài khoản chưa được giao chi nhánh, vui lòng liên hệ chủ chuỗi" kèm nút đăng xuất, không vào được trang vận hành.
- Chi nhánh đã chọn không còn nằm trong danh sách được giao: bỏ lựa chọn cũ và yêu cầu chọn lại (hoặc tự chọn nếu chỉ còn một).
- Danh sách dài: cuộn được, dễ chọn bằng cảm ứng.
- Dùng tốt ở 390 / 820 / 1280 px.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI yêu cầu người dùng được giao từ 2 chi nhánh trở lên chọn chi nhánh làm việc sau khi đăng nhập, trước khi vào trang vận hành.
- **FR-002**: Hệ thống PHẢI tự chọn chi nhánh khi người dùng chỉ được giao đúng một chi nhánh, không hiện màn chọn.
- **FR-003**: Màn chọn chi nhánh PHẢI liệt kê chi nhánh được giao (tên) và cho chọn một chi nhánh.
- **FR-004**: Thanh trên khu vực quản trị và bếp PHẢI hiển thị tên chi nhánh đang làm việc.
- **FR-005**: Khi được giao nhiều chi nhánh, thanh trên PHẢI cho đổi chi nhánh làm việc mà không cần đăng nhập lại.
- **FR-006**: Hệ thống PHẢI giữ chi nhánh đang chọn khi tải lại trang trong cùng phiên đăng nhập.
- **FR-007**: Hệ thống PHẢI xóa chi nhánh đang chọn khi đăng xuất hoặc khi phiên bị xóa.
- **FR-008**: Hệ thống PHẢI chặn trang vận hành khi chưa có chi nhánh làm việc, chuyển tới màn chọn và nhớ trang định mở để quay lại sau khi chọn.
- **FR-009**: Hệ thống PHẢI bỏ lựa chọn chi nhánh không còn thuộc danh sách được giao.
- **FR-010**: Hệ thống PHẢI báo rõ khi tài khoản không được giao chi nhánh nào và không cho vào trang vận hành.
- **FR-011**: Màn chọn và bộ chọn trên thanh trên PHẢI dùng được ở 390 / 820 / 1280 px.

## Tiêu chí thành công

- **SC-001**: Người dùng được giao nhiều chi nhánh chọn xong chi nhánh trong dưới 10 giây sau khi đăng nhập.
- **SC-002**: Đổi chi nhánh trên thanh trên hoàn tất trong tối đa 2 thao tác bấm.
- **SC-003**: 100% truy cập trang vận hành khi chưa có chi nhánh làm việc (người được giao nhiều) bị chuyển tới màn chọn (kiểm chứng bằng kiểm thử tự động).
- **SC-004**: Màn chọn và thanh trên không cuộn ngang ở 390, 820 và 1280 px.

## Thực thể chính

- **Chi nhánh được giao**: mã, tên (lấy từ thông tin người đăng nhập, đã có từ A-03).
- **Chi nhánh đang làm việc**: một trong các chi nhánh được giao, gắn với phiên hiện tại.

## Giả định

- Danh sách chi nhánh được giao đã có trong thông tin người đăng nhập (A-01, A-03); hạng mục này chỉ làm phía giao diện, không thêm API.
- Chủ chuỗi xử lý như mọi người dùng khác theo danh sách chi nhánh nhận được; tùy chọn "tất cả chi nhánh" cho báo cáo tổng hợp thuộc hạng mục khác.
- Lựa chọn lưu trong phiên trình duyệt (mất khi đóng tab/đăng xuất) để lần đăng nhập sau chọn lại, đúng nghiệp vụ "chọn chi nhánh mỗi lần đăng nhập".
- Việc lọc dữ liệu theo chi nhánh đang chọn do từng hạng mục vận hành dùng giá trị này; hạng mục này chỉ cung cấp lựa chọn và hiển thị.
- Máy chủ vẫn kiểm tra quyền theo chi nhánh; lựa chọn phía giao diện không thay thế phân quyền.

## Ngoài phạm vi

- Phân quyền theo vai trò (A-04), khóa đăng nhập sai (A-02), báo cáo tổng hợp nhiều chi nhánh, quản lý việc giao chi nhánh cho nhân viên.
