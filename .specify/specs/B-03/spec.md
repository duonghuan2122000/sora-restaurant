# Đặc tả tính năng: API danh sách / tạo / sửa chi nhánh

**Mã PBI**: B-03
**Hạng mục lộ trình**: B-03
**Ngày tạo**: 2026-12-05
**Trạng thái**: Đã duyệt (tự chọn các điểm làm rõ, xem Giả định)

## Mô tả tổng quan

Chủ chuỗi (Owner) cần tạo chi nhánh mới, xem danh sách và sửa thông tin chi nhánh (tên, mã, địa chỉ, số điện thoại). Mỗi chi nhánh có một mã ngắn duy nhất, an toàn để đặt vào đường dẫn (URL). Quản lý (Manager) chỉ xem được chi nhánh được giao. Hạng mục chỉ gồm phần API (BE); màn quản trị là B-04.

## Kịch bản & luồng người dùng

### Luồng chính
- Owner tạo chi nhánh mới với mã, tên, địa chỉ, số điện thoại → chi nhánh xuất hiện trong danh sách, trạng thái hoạt động, không tự xác nhận đơn.
- Owner xem danh sách tất cả chi nhánh; Manager chỉ thấy các chi nhánh được giao.
- Owner sửa tên, địa chỉ, số điện thoại, mã của chi nhánh → lần đọc sau thấy giá trị mới.

### Kịch bản chấp nhận
1. Owner tạo chi nhánh hợp lệ → thành công, trả đủ thông tin chi nhánh vừa tạo.
2. Owner tạo chi nhánh với mã đã tồn tại → bị từ chối, báo mã trùng.
3. Mã có chữ hoa, dấu, khoảng trắng hoặc ký tự đặc biệt (ví dụ `Sora Q1`, `sora/q1`) → bị từ chối; mã dạng `sora-q1` được chấp nhận.
4. Owner xem danh sách → thấy mọi chi nhánh; Manager được giao 1 chi nhánh → chỉ thấy chi nhánh đó.
5. Owner xem chi tiết một chi nhánh; Manager xem chi nhánh không được giao → bị từ chối.
6. Owner sửa chi nhánh, đổi mã sang mã đang dùng bởi chi nhánh khác → bị từ chối; giữ nguyên mã của chính nó → được.
7. Manager, Staff, Kitchen tạo hoặc sửa → bị từ chối "không có quyền"; chưa đăng nhập → "chưa đăng nhập".
8. Tên rỗng hoặc quá dài, số điện thoại sai định dạng → bị từ chối kèm thông báo tiếng Việt theo từng trường, dữ liệu cũ giữ nguyên.

### Trường hợp biên
- Mã có độ dài ngoài giới hạn → bị từ chối.
- Chi nhánh không tồn tại → báo không tìm thấy.
- Sửa thông tin không làm đổi giờ mở cửa, cấu hình đặt món, trạng thái (thuộc hạng mục khác).

## Yêu cầu chức năng

- **FR-001**: Owner PHẢI xem được danh sách mọi chi nhánh; Manager chỉ thấy chi nhánh được giao; Staff, Kitchen và khách bị từ chối.
- **FR-002**: Owner PHẢI xem được chi tiết từng chi nhánh; Manager chỉ xem chi nhánh được giao.
- **FR-003**: Chỉ Owner được tạo và sửa chi nhánh; vai trò khác bị từ chối (403), khách bị 401.
- **FR-004**: Mã chi nhánh bắt buộc, duy nhất toàn chuỗi, 3–50 ký tự, chỉ gồm chữ thường a–z, số 0–9 và dấu gạch ngang; không bắt đầu hoặc kết thúc bằng gạch ngang.
- **FR-005**: Tên chi nhánh bắt buộc, tối đa 100 ký tự.
- **FR-006**: Địa chỉ, nếu có, tối đa 255 ký tự; số điện thoại, nếu có, là số hợp lệ 8–15 chữ số (cho phép dấu `+` đầu); để trống nghĩa là xóa.
- **FR-007**: Chi nhánh mới mặc định trạng thái hoạt động, tự xác nhận đơn tắt, cho khách tự gọi món bật.
- **FR-008**: Dữ liệu sai không làm thay đổi dữ liệu đang lưu; lỗi trả tiếng Việt, chỉ rõ từng trường.
- **FR-009**: Việc tạo và sửa chi nhánh PHẢI được ghi nhật ký (ai, khi nào, giá trị cũ → mới).

## Tiêu chí thành công

- **SC-001**: 100% yêu cầu tạo/sửa của vai trò không phải Owner bị từ chối và không làm đổi dữ liệu.
- **SC-002**: Không thể tồn tại hai chi nhánh cùng mã; mọi mã lưu được đều dùng trực tiếp trong đường dẫn mà không cần mã hóa ký tự.
- **SC-003**: Manager không bao giờ thấy chi nhánh ngoài danh sách được giao.
- **SC-004**: Mọi lỗi nhập liệu trả thông báo tiếng Việt chỉ rõ trường sai.

## Thực thể chính

- Chi nhánh: mã, tên, địa chỉ, số điện thoại, trạng thái, cấu hình đặt món/tự xác nhận (đã có sẵn, chỉ đặt mặc định khi tạo).

## Giả định

- [Tự chọn] Manager chỉ được xem (không sửa) chi nhánh được giao: nghiệp vụ nêu "tạo/đóng chi nhánh" là quyền Owner và Manager không có quyền sửa cài đặt chuỗi; cấu hình vận hành của Manager thuộc B-07.
- [Tự chọn] Cho phép đổi mã khi sửa (vẫn duy nhất): mã chưa được in vào QR ở giai đoạn này.
- [Tự chọn] Danh sách trả hết (số chi nhánh nhỏ), sắp theo tên, không phân trang.
- Nhật ký dùng hàm ghi nhật ký chung đã có (N-10).

## Ngoài phạm vi

- Màn quản trị (B-04), giờ mở cửa/ngày nghỉ (B-05, B-06), cấu hình đặt món/tự xác nhận (B-07), tạm đóng/mở lại (B-08), sao chép chi nhánh, xóa chi nhánh.
