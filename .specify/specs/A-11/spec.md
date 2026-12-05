# Đặc tả tính năng: Form nhân viên, khóa và đặt lại mật khẩu

**Mã PBI**: A-11
**Hạng mục lộ trình**: A-11
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch (tự chọn các điểm làm rõ, xem Giả định)

## Mô tả tổng quan

Từ màn danh sách nhân viên (A-10), Owner và Manager cần tạo nhân viên mới, sửa thông tin, khóa/mở khóa tài khoản và đặt lại mật khẩu ngay trên giao diện quản trị. Chỉ phần giao diện (FE), dùng các API đã có ở A-07, A-08, A-09. Lỗi do máy chủ trả về phải hiện đúng ở ô nhập tương ứng.

## Kịch bản & luồng người dùng

### Luồng chính
- Bấm "Thêm nhân viên" → điền tên, email và/hoặc số điện thoại, mật khẩu khởi tạo, vai trò, chi nhánh (và trạm nếu là bếp) → lưu → quay lại danh sách, thấy người mới.
- Bấm "Sửa" ở một dòng → form có sẵn dữ liệu hiện tại → đổi tên, liên hệ, chi nhánh, vai trò (chỉ Owner), trạm → lưu.
- Bấm "Khóa" / "Mở khóa" ở một dòng → hộp xác nhận → trạng thái dòng đổi ngay.
- Bấm "Đặt lại mật khẩu" → nhập mật khẩu mới → xác nhận → thông báo thành công.

### Kịch bản chấp nhận
1. Tạo nhân viên hợp lệ → thông báo thành công, danh sách làm mới và có người mới.
2. Gửi form thiếu ô bắt buộc hoặc trùng email/số điện thoại → lỗi hiện ngay dưới đúng ô bị lỗi, giữ nguyên dữ liệu đã nhập.
3. Mật khẩu dưới 8 ký tự → lỗi ngay ở ô mật khẩu (cả khi tạo và khi đặt lại).
4. Chọn vai trò Bếp → hiện ô "Trạm" bắt buộc và chỉ cho chọn đúng một chi nhánh; vai trò khác không có ô Trạm.
5. Manager mở form → chỉ chọn được vai trò Phục vụ/Bếp, chỉ liệt kê chi nhánh của mình; không có lựa chọn đổi vai trò khi sửa.
6. Sửa nhân viên → lưu thành công, dòng trong danh sách cập nhật; không có ô mật khẩu hay trạng thái trong form sửa.
7. Khóa tài khoản → có hộp xác nhận; sau khi xác nhận dòng hiện "Đã khóa" và nút đổi thành "Mở khóa".
8. Đặt lại mật khẩu thành công → hiện thông báo, mật khẩu đã nhập không còn hiển thị.
9. Máy chủ từ chối (403/404) hoặc mất mạng → thông báo tiếng Việt rõ ràng, không mất dữ liệu form.
10. Bấm lưu liên tục → chỉ gửi một yêu cầu, nút ở trạng thái đang xử lý.

### Trường hợp biên
- Không cho khóa chính mình và không có nút khóa/đặt lại mật khẩu cho tài khoản Owner (ẩn hoặc vô hiệu hóa kèm lý do).
- Nhân viên đã bị xóa/không còn trong phạm vi khi đang sửa → thông báo "không tìm thấy" và quay lại danh sách.
- Đổi vai trò sang Bếp hoặc đổi chi nhánh của Bếp mà chưa chọn trạm → lỗi ở ô Trạm.
- Dùng tốt ở 390 px, 820 px, ≥ 1280 px; hỗ trợ sáng/tối.

## Yêu cầu chức năng

- **FR-001**: Màn danh sách nhân viên PHẢI có nút "Thêm nhân viên" và, ở mỗi dòng, các thao tác Sửa, Khóa/Mở khóa, Đặt lại mật khẩu; chỉ hiện với Owner/Manager.
- **FR-002**: Form tạo PHẢI gồm tên, email, số điện thoại (ít nhất một trong hai), mật khẩu khởi tạo (≥ 8 ký tự), vai trò, chi nhánh (≥ 1); Bếp có thêm trạm bắt buộc (Bếp / Bar / Quầy) và đúng một chi nhánh.
- **FR-003**: Form sửa PHẢI nạp sẵn dữ liệu hiện tại, cho đổi tên, email, số điện thoại, chi nhánh, trạm; vai trò chỉ Owner đổi được; KHÔNG chứa mật khẩu hay trạng thái hoạt động.
- **FR-004**: Lựa chọn vai trò và chi nhánh PHẢI theo phạm vi người dùng: Manager chỉ vai trò Phục vụ/Bếp và chi nhánh của mình.
- **FR-005**: Lỗi theo trường từ máy chủ PHẢI hiện dưới đúng ô; lỗi chung (403, 404, mạng) hiện thành thông báo tiếng Việt; dữ liệu đã nhập được giữ lại.
- **FR-006**: Khóa và mở khóa PHẢI có hộp xác nhận; sau khi thành công, trạng thái trong danh sách cập nhật mà không phải tải lại trang.
- **FR-007**: Đặt lại mật khẩu PHẢI yêu cầu nhập mật khẩu mới (≥ 8 ký tự) có xác nhận lại; mật khẩu không được lưu lại hay hiển thị sau khi xong.
- **FR-008**: Không cung cấp thao tác khóa/đặt lại mật khẩu cho Owner, và không cho khóa chính mình.
- **FR-009**: Mọi nút gửi PHẢI chống bấm nhiều lần và hiện trạng thái đang xử lý.
- **FR-010**: Sau khi tạo/sửa/khóa/đặt lại mật khẩu thành công, danh sách PHẢI phản ánh dữ liệu mới và giữ bộ lọc đang chọn.

## Tiêu chí thành công

- **SC-001**: Người quản lý tạo xong một nhân viên mới trong dưới 1 phút.
- **SC-002**: 100% lỗi theo trường do máy chủ trả về hiện đúng ô tương ứng.
- **SC-003**: Khóa một tài khoản hoàn tất trong tối đa 2 thao tác sau khi mở danh sách (bấm Khóa, xác nhận).
- **SC-004**: Form dùng được không cuộn ngang ở 390 px, 820 px và ≥ 1280 px.

## Thực thể chính

- Nhân viên: tên, email, điện thoại, vai trò, hoạt động, các chi nhánh, trạm — do A-07/A-08/A-09 cung cấp.
- Chi nhánh: để đổ ô chọn chi nhánh.

## Giả định

- [Tự chọn] Form mở trong hộp thoại/ngăn trượt ngay trên màn danh sách, không thêm route riêng.
- [Tự chọn] Mật khẩu khởi tạo và mật khẩu đặt lại do người thao tác tự nhập (khớp A-09), không tự sinh.
- [Tự chọn] Việc thu hồi phiên đăng nhập đang mở khi khóa/đặt lại mật khẩu thuộc phía máy chủ (A-12); màn này không xử lý.
- [Tự chọn] Phân quyền hiển thị ở FE chỉ để tiện dụng; máy chủ là chốt chặn thật.

## Ngoài phạm vi

- Thu hồi phiên đăng nhập (A-12) và ngưỡng khóa đăng nhập sai (A-13).
- Xóa nhân viên, tải ảnh đại diện, nhật ký thao tác trên giao diện.
