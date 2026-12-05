# Đặc tả tính năng: Màn danh sách nhân viên

**Mã PBI**: A-10
**Hạng mục lộ trình**: A-10
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch (tự chọn các điểm làm rõ, xem Giả định)

## Mô tả tổng quan

Chủ chuỗi (Owner) và Quản lý chi nhánh (Manager) cần một màn trong trang quản trị để xem danh sách nhân viên, lọc theo vai trò, chi nhánh, trạng thái hoạt động và tìm theo từ khóa. Owner thấy mọi người; Manager chỉ thấy người thuộc chi nhánh mình. Chỉ phần giao diện (FE), dùng API nhân viên (A-07).

## Kịch bản & luồng người dùng

### Luồng chính
- Owner/Manager mở mục "Nhân viên" → thấy danh sách (tên, vai trò, chi nhánh, liên hệ, trạng thái) theo từng trang.
- Chọn vai trò / chi nhánh / trạng thái hoặc gõ từ khóa → danh sách cập nhật theo bộ lọc, quay về trang 1.

### Kịch bản chấp nhận
1. Mở màn → danh sách hiển thị đúng các nhân viên máy chủ trả về, kèm tổng số.
2. Chọn vai trò "Nhân viên phục vụ" → chỉ gọi lại danh sách với bộ lọc vai trò đó.
3. Chọn một chi nhánh → danh sách lọc theo chi nhánh; ô chọn chi nhánh chỉ liệt kê chi nhánh người dùng được xem.
4. Lọc "Đã khóa" → chỉ thấy tài khoản bị khóa, có nhãn "Đã khóa".
5. Gõ từ khóa (tên/email/điện thoại) → danh sách lọc theo từ khóa, không gọi máy chủ ở từng phím gõ.
6. Nhiều hơn một trang → có nút Trước/Sau, hiện "Trang x / y"; đổi bộ lọc quay lại trang 1.
7. Không có kết quả → thông báo "Không có nhân viên phù hợp" và nút xóa bộ lọc.
8. Lỗi tải (mất mạng, 403…) → thông báo tiếng Việt và nút Thử lại.
9. Vai trò Staff/Kitchen không thấy mục menu và bị chuyển về trang chính khi mở trực tiếp.

### Trường hợp biên
- Nhân viên làm nhiều chi nhánh: hiện đủ tên các chi nhánh; bếp có thêm trạm.
- Chỉ có email hoặc chỉ có số điện thoại: hiện thông tin có.
- Đổi bộ lọc khi yêu cầu cũ chưa về: chỉ kết quả của yêu cầu mới nhất được hiển thị.
- Dùng tốt ở 390 px, 820 px, ≥ 1280 px; hỗ trợ sáng/tối.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI có màn quản trị danh sách nhân viên, truy cập từ mục "Nhân viên" của menu quản trị.
- **FR-002**: Chỉ Owner và Manager vào được màn; Staff/Kitchen không thấy mục menu và bị chuyển đi khi mở trực tiếp.
- **FR-003**: Mỗi dòng PHẢI hiện tên, vai trò (tiếng Việt), các chi nhánh (kèm trạm nếu có), email/số điện thoại và trạng thái Hoạt động/Đã khóa.
- **FR-004**: Hệ thống PHẢI cho lọc theo vai trò, chi nhánh, trạng thái và từ khóa, kết hợp được với nhau.
- **FR-005**: Danh sách PHẢI phân trang; đổi bộ lọc quay về trang 1.
- **FR-006**: Hệ thống PHẢI hiển thị trạng thái đang tải, rỗng và lỗi (có Thử lại).
- **FR-007**: Từ khóa PHẢI được chờ ngắn trước khi gửi để tránh gọi máy chủ ở từng phím.

## Tiêu chí thành công

- **SC-001**: Người quản lý tìm được một nhân viên theo tên hoặc lọc theo vai trò trong dưới 30 giây.
- **SC-002**: 100% bộ lọc được chọn thể hiện đúng trong yêu cầu gửi máy chủ.
- **SC-003**: Màn dùng được không cuộn ngang ở 390 px, 820 px và ≥ 1280 px.

## Thực thể chính

- Nhân viên: tên, email, điện thoại, vai trò, hoạt động, các chi nhánh (kèm trạm) — do A-07 cung cấp.
- Chi nhánh: để đổ ô lọc (do B-03 cung cấp).

## Giả định

- [Tự chọn] Thêm lọc "trạng thái" và ô tìm kiếm vì API A-07 đã hỗ trợ, tiêu chí lộ trình chỉ nêu vai trò/chi nhánh.
- [Tự chọn] Phân quyền FE chỉ để tiện dụng; máy chủ là chốt chặn thật.
- [Tự chọn] Chưa có nút thêm/sửa/khóa/đặt lại mật khẩu — thuộc A-11.
- Số mỗi trang dùng mặc định 20 của máy chủ.

## Ngoài phạm vi

- Form tạo/sửa, khóa/mở khóa, đặt lại mật khẩu (A-11).
