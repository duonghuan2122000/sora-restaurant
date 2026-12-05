# Đặc tả tính năng: Nhật ký thao tác (audit log)

**Mã PBI**: N-10
**Hạng mục lộ trình**: N-10
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Mọi thao tác nhạy cảm (sửa giá, hủy món, đóng bàn, sửa menu, duyệt món) phải để lại dấu vết: ai làm, ở chi nhánh nào, lúc nào, giá trị cũ và mới. Hạng mục này tạo nơi lưu nhật ký và một hàm dùng chung để các tính năng sau chỉ cần gọi một dòng là ghi được. Chưa có API hay màn hình xem nhật ký.

## Kịch bản & luồng người dùng

### Luồng chính

Lập trình viên chạy cập nhật cấu trúc dữ liệu để có bảng nhật ký. Khi một tính năng nghiệp vụ thực hiện thao tác nhạy cảm, nó gọi hàm ghi nhật ký, truyền người thực hiện, chi nhánh, loại hành động, đối tượng bị tác động, giá trị trước và sau; một dòng nhật ký được lưu kèm thời điểm.

### Kịch bản chấp nhận

1. **Given** cơ sở dữ liệu sạch **When** chạy cập nhật cấu trúc **Then** có bảng nhật ký với đủ cột: chi nhánh, người dùng, hành động, đối tượng, mã đối tượng, giá trị trước, giá trị sau, thời điểm.
2. **Given** một người dùng và một chi nhánh **When** ghi nhật ký với giá trị trước/sau dạng cấu trúc **Then** đọc lại đúng người, chi nhánh, hành động, đối tượng và nguyên vẹn giá trị trước/sau.
3. **Given** thao tác không có giá trị trước (tạo mới) hoặc không có giá trị sau (xóa) **When** ghi **Then** được chấp nhận, phần thiếu để trống.
4. **Given** thao tác của Owner không gắn chi nhánh cụ thể (sửa menu chung) **When** ghi không chi nhánh **Then** được chấp nhận.
5. **Given** người dùng hoặc chi nhánh về sau bị xóa **When** đọc lại nhật ký **Then** dòng nhật ký vẫn còn (không bị xóa theo).
6. **Given** hành động hoặc đối tượng để trống **When** ghi **Then** bị từ chối.
7. **Given** cập nhật đã chạy **When** hoàn tác rồi chạy lại **Then** thành công.

### Trường hợp biên

- Giá trị trước/sau có thể là bất kỳ cấu trúc dữ liệu (kể cả tiếng Việt có dấu) và phải lưu/đọc lại không biến đổi.
- Nhật ký chỉ ghi thêm, hàm dùng chung không cung cấp sửa/xóa.
- Mã đối tượng có thể trống với thao tác không gắn một bản ghi cụ thể.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI có bảng nhật ký gồm chi nhánh, người dùng, hành động, đối tượng, mã đối tượng, giá trị trước, giá trị sau, thời điểm.
- **FR-002**: Hệ thống PHẢI có một hàm dùng chung nhận người thực hiện, chi nhánh, hành động, đối tượng, mã đối tượng, giá trị trước và sau để ghi một dòng.
- **FR-003**: Chi nhánh, người dùng, mã đối tượng, giá trị trước và giá trị sau PHẢI cho phép để trống; hành động và đối tượng PHẢI bắt buộc.
- **FR-004**: Xóa người dùng hoặc chi nhánh KHÔNG ĐƯỢC xóa nhật ký liên quan.
- **FR-005**: Thời điểm PHẢI tự ghi theo lúc thực hiện.
- **FR-006**: Bảng PHẢI có chỉ mục phục vụ tra cứu theo chi nhánh + thời gian và theo đối tượng.
- **FR-007**: Cập nhật PHẢI hoàn tác và chạy lại được; không có cột tenant.
- **FR-008**: Hàm dùng chung PHẢI có kiểm thử tự động bao phủ các kịch bản trên.

## Tiêu chí thành công

- **SC-001**: 100% cột nhật ký ở mục 8 của nghiệp vụ tồn tại.
- **SC-002**: Giá trị trước/sau đọc lại giống hệt giá trị đã ghi trong 100% ca kiểm thử.
- **SC-003**: Xóa người dùng/chi nhánh không làm mất dòng nhật ký nào.
- **SC-004**: Toàn bộ kiểm thử tự động (cũ và mới) qua trên cơ sở dữ liệu sạch.

## Thực thể chính

- **Nhật ký thao tác**: chi nhánh (trống được), người dùng (trống được), hành động, đối tượng, mã đối tượng, giá trị trước, giá trị sau, thời điểm.

## Giả định

- Hành động và đối tượng là chuỗi tự do; danh mục giá trị do từng tính năng gọi hàm quy định.
- Khi người dùng/chi nhánh bị xóa, tham chiếu trong nhật ký được đặt về trống để giữ lịch sử.
- Cột thời điểm tên `at` theo mục 8, không dùng cột tạo/sửa chung.

## Ngoài phạm vi

- API/màn hình xem nhật ký, chính sách lưu trữ/dọn nhật ký.
- Việc gọi hàm từ các thao tác cụ thể (D-06, E-03, S-05, P-04…).
