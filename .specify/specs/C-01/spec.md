# Đặc tả tính năng: Danh mục thực đơn (thêm/sửa/ẩn/xóa, khung giờ)

**Mã PBI**: C-01
**Hạng mục lộ trình**: C-01
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Chủ chuỗi (Owner) quản lý danh mục của menu chung: thêm, đổi tên, ẩn/hiện, xóa danh mục và đặt khung giờ hiển thị tùy chọn (vd. "Bữa sáng" 6:00–10:00). Danh mục là nền cho món ăn ở các hạng mục sau. Phạm vi hạng mục này chỉ gồm dữ liệu và chức năng phía máy chủ; chưa có màn hình và chưa có kéo thả sắp thứ tự (hạng mục khác).

Nghiệp vụ: `docs/nghiep-vu.md` mục 4.1, 4.7, BR-08, BR-10.

## Kịch bản & luồng người dùng

### Luồng chính

1. Owner xem danh sách danh mục của menu chung theo thứ tự hiển thị.
2. Owner thêm danh mục mới (tên, tùy chọn khung giờ); danh mục mới mặc định hiện và nằm cuối danh sách.
3. Owner đổi tên, đổi khung giờ, ẩn hoặc hiện lại một danh mục.
4. Owner xóa danh mục không còn món nào; danh mục còn món thì bị từ chối kèm thông báo yêu cầu chuyển hoặc xóa món trước.

### Kịch bản chấp nhận

1. **Given** Owner đã đăng nhập **When** thêm danh mục "Bữa sáng" khung giờ 06:00–10:00 **Then** danh mục được tạo, hiện, có thứ tự cuối và đúng khung giờ.
2. **Given** đã có danh mục "Đồ uống" **When** thêm danh mục khác tên "đồ uống" **Then** bị từ chối (trùng tên, không phân biệt hoa thường).
3. **Given** danh mục tồn tại **When** Owner sửa tên và/hoặc khung giờ **Then** thay đổi được lưu; khung giờ rỗng nghĩa là hiển thị cả ngày.
4. **Given** danh mục đang hiện **When** Owner ẩn nó **Then** trạng thái thành ẩn, dữ liệu giữ nguyên; hiện lại thì trở về hiện.
5. **Given** danh mục không có món **When** Owner xóa **Then** danh mục biến mất khỏi danh sách.
6. **Given** danh mục còn món **When** Owner xóa **Then** bị từ chối, danh mục và món giữ nguyên, thông báo tiếng Việt nêu phải chuyển hoặc xóa món trước.
7. **Given** người dùng là Manager, Staff hoặc Kitchen **When** thêm/sửa/ẩn/xóa danh mục **Then** bị từ chối 403.
8. **Given** chưa đăng nhập **When** gọi chức năng nào **Then** 401.
9. **Given** khung giờ chỉ có một đầu hoặc giờ không hợp lệ **When** lưu **Then** bị từ chối với lỗi nêu rõ trường sai.

### Trường hợp biên

- Tên: 1–60 ký tự sau khi bỏ khoảng trắng đầu/cuối; tên toàn khoảng trắng bị từ chối.
- Khung giờ phải có đủ hai đầu hoặc không có; giờ bắt đầu khác giờ kết thúc. Bắt đầu lớn hơn kết thúc được hiểu là qua nửa đêm (vd. 18:00–02:00).
- Danh mục không tồn tại hoặc đã xóa → 404.
- Xóa là xóa mềm để đơn/phiên đang mở không mất tên (BR-10); tên của danh mục đã xóa được dùng lại.
- Ẩn danh mục còn món vẫn được phép.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI lưu danh mục của menu chung gồm: tên, thứ tự hiển thị, trạng thái hiện/ẩn, khung giờ hiển thị tùy chọn (giờ bắt đầu, giờ kết thúc).
- **FR-002**: Chỉ Owner được thêm, sửa, ẩn/hiện, xóa, xem danh mục; vai trò khác nhận 403, chưa đăng nhập nhận 401.
- **FR-003**: Hệ thống PHẢI cho Owner xem danh sách danh mục (kể cả ẩn) theo thứ tự hiển thị, và xem một danh mục theo mã.
- **FR-004**: Khi thêm, hệ thống PHẢI kiểm tên hợp lệ (1–60 ký tự) và không trùng danh mục chưa xóa khác (không phân biệt hoa thường); danh mục mới có thứ tự cuối.
- **FR-005**: Hệ thống PHẢI cho sửa tên, khung giờ và ẩn/hiện, với cùng quy tắc kiểm tra như khi thêm.
- **FR-006**: Khung giờ PHẢI gồm đủ hai đầu dạng giờ:phút hoặc để trống cả hai; không cho giờ bắt đầu bằng giờ kết thúc.
- **FR-007**: Hệ thống PHẢI từ chối xóa danh mục còn món (món chưa xóa), giữ nguyên dữ liệu, kèm thông báo tiếng Việt.
- **FR-008**: Xóa danh mục không còn món PHẢI là xóa mềm.
- **FR-009**: Lỗi PHẢI theo định dạng lỗi chung của API (mã lỗi + thông báo tiếng Việt, lỗi theo trường).

## Tiêu chí thành công

- **SC-001**: 100% thao tác thay đổi danh mục bởi người không phải Owner bị từ chối, không làm đổi dữ liệu.
- **SC-002**: Không có trường hợp nào danh mục còn món bị xóa (kiểm thử đủ trường hợp có/không có món).
- **SC-003**: Owner thêm một danh mục có khung giờ bằng một thao tác và thấy ngay trong danh sách đúng thứ tự.
- **SC-004**: Mọi quy tắc kiểm tra dữ liệu (tên, trùng tên, khung giờ) có ít nhất một kịch bản kiểm thử đạt.

## Thực thể chính

- **Danh mục**: tên, thứ tự, hiện/ẩn, khung giờ hiển thị (tùy chọn), thời điểm xóa mềm. Thuộc menu chung; dữ liệu có chỗ gắn chi nhánh (null = chung) cho mở rộng sau.

## Giả định

- Hạng mục chỉ quản lý danh mục chung (menu chung do Owner quản lý, nghiệp vụ 4.7); danh mục riêng chi nhánh chưa có chức năng. (Tự chọn: ít phạm vi nhất.)
- Bảng món chưa tồn tại (C-03). Quy tắc "không xóa khi còn món" được dựng thành một điểm kiểm tra đếm món; hiện luôn trả 0 và C-03 sẽ nối vào bảng món thật. Kiểm thử phải chứng minh quy tắc bằng cách giả lập có món.
- Kéo thả sắp xếp là C-13; hạng mục này chỉ gán thứ tự cuối khi thêm.
- Việc món "không gọi được ngoài khung giờ" thuộc truy vấn menu (E-10); hạng mục này chỉ lưu khung giờ.
- Giờ lưu theo giờ địa phương của quán, không kèm múi giờ.

## Ngoài phạm vi

- Màn hình quản trị danh mục (C-02), kéo thả sắp thứ tự (C-13, C-14).
- Bảng món và quản lý món (C-03 trở đi), ghi đè danh mục theo chi nhánh.
- Hiển thị menu cho khách.
