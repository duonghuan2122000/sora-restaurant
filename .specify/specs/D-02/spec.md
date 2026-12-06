# Đặc tả tính năng: Màn khu vực

**Mã PBI**: D-02
**Hạng mục lộ trình**: D-02
**Ngày tạo**: 2026-12-06
**Trạng thái**: Sẵn sàng lập kế hoạch (tự chọn các điểm làm rõ, xem Giả định)

## Mô tả tổng quan

Owner và Manager quản lý khu vực (Tầng 1, Sân vườn, Phòng VIP...) của một chi nhánh ngay trên giao diện quản trị: xem danh sách theo thứ tự, thêm, đổi tên, sắp xếp lại thứ tự và xóa khu vực. Chỉ phần giao diện (FE), dùng API khu vực đã có ở D-01 (`.specify/specs/D-01/contracts/areas.md`, nhóm `/branches/{branch}/areas`, cần phiên đăng nhập và vai trò Owner/Manager theo chi nhánh được giao). Nghiệp vụ: `docs/nghiep-vu.md` mục "Khu vực & bàn".

## Kịch bản & luồng người dùng

### Luồng chính

- Owner/Manager chọn một chi nhánh (đã có cơ chế chọn chi nhánh từ B-04/N-17) → mở mục "Khu vực" → thấy danh sách khu vực của chi nhánh đó theo thứ tự hiển thị.
- Bấm "Thêm khu vực" → nhập tên → lưu → khu vực mới xuất hiện ở cuối danh sách.
- Bấm "Sửa" trên một dòng → đổi tên → lưu.
- Kéo thả (hoặc nút lên/xuống) để đổi thứ tự → gửi thứ tự mới lên server.
- Bấm "Xóa" → xác nhận → khu vực biến mất; nếu khu vực còn bàn thì bị từ chối kèm thông báo.

### Kịch bản chấp nhận

1. Mở màn → thấy toàn bộ khu vực của chi nhánh đang chọn theo đúng thứ tự `sort` server trả về.
2. Thêm khu vực hợp lệ (1–60 ký tự sau khi bỏ khoảng trắng đầu/cuối) → thông báo thành công, danh sách có thêm dòng mới ở cuối.
3. Tên rỗng hoặc quá 60 ký tự → báo lỗi dưới ô tên trước khi gửi; tên trùng trong chi nhánh (422 từ máy chủ) → báo lỗi dưới đúng ô, giữ nguyên dữ liệu đã nhập.
4. Đổi tên thành công → dòng cập nhật tên mới không cần tải lại trang.
5. Kéo thả đổi thứ tự → gọi API sắp xếp lại; thành công thì giữ thứ tự mới; lỗi thì khôi phục thứ tự cũ và báo lỗi.
6. Xóa khu vực không còn bàn → xác nhận → biến mất khỏi danh sách.
7. Xóa khu vực còn bàn (409 `area_not_empty`) → thông báo "Khu vực còn bàn, hãy chuyển hoặc xóa bàn trước", khu vực còn nguyên trong danh sách.
8. Đổi chi nhánh đang chọn → danh sách khu vực tải lại theo chi nhánh mới.
9. 403/404/mất mạng → thông báo tiếng Việt, không mất dữ liệu đang nhập trong form; 404 khi sửa/xóa → làm mới danh sách.
10. Bấm lưu/xóa liên tục → chỉ gửi một yêu cầu.
11. Danh sách có trạng thái tải, rỗng (gợi ý thêm khu vực đầu tiên), lỗi tải kèm nút thử lại.
12. Staff, Kitchen hoặc người chưa đăng nhập không vào được màn (về trang chính); Manager chỉ thấy/chọn được chi nhánh mình được giao.

### Trường hợp biên

- Dùng tốt ở 390 px, 820 px, ≥ 1280 px; hỗ trợ sáng/tối.
- Chi nhánh chưa có khu vực nào → danh sách rỗng với gợi ý thêm.

## Yêu cầu chức năng

- **FR-001**: Màn PHẢI liệt kê khu vực của chi nhánh đang chọn theo đúng thứ tự `sort` server trả về.
- **FR-002**: Màn PHẢI chỉ dành cho Owner/Manager (khớp quyền API D-01); Manager chỉ thao tác trên chi nhánh được giao.
- **FR-003**: Form thêm/sửa khu vực PHẢI chỉ có tên (1–60 ký tự), kiểm tra sơ bộ cùng quy tắc nghiệp vụ trước khi gửi.
- **FR-004**: Lỗi theo trường từ máy chủ (`name`) PHẢI hiện dưới đúng ô; lỗi chung (403/404/mạng) hiện thông báo tiếng Việt.
- **FR-005**: Màn PHẢI cho sắp xếp lại thứ tự khu vực (kéo thả hoặc nút lên/xuống) và gọi API sắp xếp trong một thao tác; lỗi thì khôi phục thứ tự cũ.
- **FR-006**: PHẢI có thao tác xóa kèm xác nhận; lỗi `area_not_empty` có thông báo riêng, không xóa khỏi danh sách.
- **FR-007**: Nút gửi/xóa PHẢI chống bấm nhiều lần.
- **FR-008**: Sau mọi thay đổi, danh sách PHẢI phản ánh dữ liệu mới không cần tải lại trang.

## Tiêu chí thành công

- **SC-001**: Owner/Manager thêm một khu vực trong dưới 30 giây.
- **SC-002**: 100% lỗi theo trường từ máy chủ hiện đúng ô.
- **SC-003**: Người không phải Owner/Manager không truy cập được màn; Manager không thấy khu vực của chi nhánh không được giao.
- **SC-004**: Không cuộn ngang ở 390 / 820 / ≥ 1280 px.
- **SC-005**: Thứ tự khu vực hiển thị luôn khớp với thứ tự đã lưu trên server sau khi sắp xếp lại.

## Thực thể chính

- Khu vực: `{id, name, sort}` (D-01), thuộc một chi nhánh.

## Giả định

- [Tự chọn] Màn ở `/admin/branches/{branch}/areas` (hoặc tab "Khu vực" trong màn chi tiết chi nhánh của B-04); chọn chi nhánh dùng lại cơ chế hiện có, không làm lại.
- [Tự chọn] Form mở trong hộp thoại trên màn danh sách, không route riêng (như B-04, C-02).
- [Tự chọn] Kéo thả sắp thứ tự dùng thư viện đã có sẵn trong dự án (nếu chưa có thì dùng nút lên/xuống đơn giản để không vượt phạm vi 4 giờ); cả hai cách đều gọi API `reorder` của D-01.
- [Tự chọn] Không hiển thị số bàn trong từng khu vực ở màn này (API D-01 không trả); xóa khu vực còn bàn dựa vào lỗi 409.

## Ngoài phạm vi

- Quản lý bàn và mã QR (D-03 trở đi).
- Sơ đồ bàn trực tiếp cho nhân viên (làn S).
- Sao chép khu vực khi sao chép chi nhánh (làn B).
