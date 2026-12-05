# Đặc tả tính năng: Màn danh sách + form chi nhánh

**Mã PBI**: B-04
**Hạng mục lộ trình**: B-04
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch (tự chọn các điểm làm rõ, xem Giả định)

## Mô tả tổng quan

Chủ chuỗi (Owner) cần xem danh sách chi nhánh, tạo chi nhánh mới và sửa thông tin chi nhánh (mã, tên, địa chỉ, số điện thoại) ngay trên giao diện quản trị. Quản lý (Manager) chỉ xem các chi nhánh được giao. Chỉ phần giao diện (FE), dùng API đã có ở B-03. Lỗi do máy chủ trả về phải hiện đúng ở ô nhập tương ứng.

## Kịch bản & luồng người dùng

### Luồng chính
- Owner/Manager mở mục "Chi nhánh" trên thanh điều hướng → thấy danh sách chi nhánh (Owner: tất cả; Manager: được giao) gồm mã, tên, địa chỉ, số điện thoại, trạng thái.
- Owner bấm "Thêm chi nhánh" → điền mã, tên, địa chỉ, số điện thoại → lưu → danh sách có chi nhánh mới.
- Owner bấm "Sửa" ở một dòng → form nạp sẵn dữ liệu → đổi → lưu → dòng cập nhật.

### Kịch bản chấp nhận
1. Owner mở màn → thấy mọi chi nhánh sắp theo tên; có nút "Thêm chi nhánh" và "Sửa" ở từng dòng.
2. Manager mở màn → chỉ thấy chi nhánh được giao, không có nút thêm/sửa.
3. Staff/Kitchen không vào được màn (bị chuyển về trang chính).
4. Tạo chi nhánh hợp lệ → thông báo thành công, danh sách làm mới.
5. Mã trùng hoặc sai dạng, tên rỗng/quá dài, số điện thoại sai → lỗi hiện dưới đúng ô, giữ nguyên dữ liệu đã nhập.
6. Mã nhập có chữ hoa/khoảng trắng → báo lỗi dạng mã ngay ở ô trước khi gửi (kèm gợi ý định dạng `a-z 0-9 -`).
7. Sửa chi nhánh → lưu thành công, dòng cập nhật; để trống địa chỉ/số điện thoại nghĩa là xóa.
8. Máy chủ từ chối (403/404) hoặc mất mạng → thông báo tiếng Việt rõ ràng, không mất dữ liệu form.
9. Bấm lưu liên tục → chỉ gửi một yêu cầu, nút ở trạng thái đang xử lý.
10. Danh sách có trạng thái tải, rỗng và lỗi tải kèm nút thử lại.

### Trường hợp biên
- Chi nhánh không còn tồn tại khi đang sửa → thông báo "không tìm thấy" và làm mới danh sách.
- Dùng tốt ở 390 px, 820 px, ≥ 1280 px; hỗ trợ sáng/tối.

## Yêu cầu chức năng

- **FR-001**: Màn danh sách PHẢI hiển thị mã, tên, địa chỉ, số điện thoại, trạng thái hoạt động của từng chi nhánh mà người dùng được phép xem.
- **FR-002**: Nút "Thêm chi nhánh" và "Sửa" PHẢI chỉ hiện với Owner; Manager chỉ xem.
- **FR-003**: Staff, Kitchen và khách PHẢI không vào được màn này.
- **FR-004**: Form PHẢI gồm mã, tên (bắt buộc), địa chỉ, số điện thoại; kiểm tra sơ bộ theo cùng quy tắc nghiệp vụ B-03 (mã 3–50 ký tự `a-z 0-9 -`, không đầu/cuối `-`; tên ≤ 100; địa chỉ ≤ 255; số điện thoại 8–15 chữ số, cho phép `+` đầu).
- **FR-005**: Form sửa PHẢI nạp sẵn dữ liệu hiện tại và không chứa trạng thái, giờ mở cửa hay cấu hình đặt món (thuộc hạng mục khác).
- **FR-006**: Lỗi theo trường từ máy chủ PHẢI hiện dưới đúng ô; lỗi chung hiện thành thông báo tiếng Việt; dữ liệu đã nhập được giữ lại.
- **FR-007**: Nút gửi PHẢI chống bấm nhiều lần và hiện trạng thái đang xử lý.
- **FR-008**: Sau khi tạo/sửa thành công, danh sách PHẢI phản ánh dữ liệu mới mà không tải lại trang.
- **FR-009**: Mục "Chi nhánh" PHẢI có trên thanh điều hướng quản trị cho Owner và Manager.

## Tiêu chí thành công

- **SC-001**: Owner tạo xong một chi nhánh mới trong dưới 1 phút.
- **SC-002**: 100% lỗi theo trường do máy chủ trả về hiện đúng ô tương ứng.
- **SC-003**: 100% người dùng không phải Owner/Manager không truy cập được màn; Manager không thấy nút thêm/sửa.
- **SC-004**: Màn và form dùng được không cuộn ngang ở 390 px, 820 px và ≥ 1280 px.

## Thực thể chính

- Chi nhánh: mã, tên, địa chỉ, số điện thoại, trạng thái hoạt động — do B-03 cung cấp.

## Giả định

- [Tự chọn] Form mở trong hộp thoại ngay trên màn danh sách, không thêm route riêng (giống A-11).
- [Tự chọn] Manager chỉ xem (đúng B-03), nên không có nút sửa với Manager.
- [Tự chọn] Danh sách không phân trang và không lọc (số chi nhánh nhỏ, B-03 trả hết).
- [Tự chọn] Phân quyền hiển thị ở FE chỉ để tiện dụng; máy chủ là chốt chặn thật.
- [Tự chọn] Cho phép đổi mã khi sửa (khớp B-03), có chú thích rằng mã dùng trong đường dẫn.

## Ngoài phạm vi

- Giờ mở cửa/ngày nghỉ (B-05, B-06), cấu hình đặt món/tự xác nhận (B-07), tạm đóng/mở lại (B-08), sao chép và xóa chi nhánh.
