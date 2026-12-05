# Đặc tả tính năng: Màn danh mục

**Mã PBI**: C-02
**Hạng mục lộ trình**: C-02
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch (tự chọn các điểm làm rõ, xem Giả định)

## Mô tả tổng quan

Chủ chuỗi (Owner) quản lý danh mục thực đơn ngay trên giao diện quản trị: xem danh sách, thêm, sửa tên, đặt khung giờ hiển thị, ẩn/hiện và xóa danh mục. Chỉ phần giao diện (FE), dùng API danh mục đã có ở C-01 (`.specify/specs/C-01/contracts/api.md`, nhóm `/menu/categories`, cần phiên đăng nhập và vai trò Owner). Nghiệp vụ: `docs/nghiep-vu.md` mục 4.1.

## Kịch bản & luồng người dùng

### Luồng chính
- Owner mở mục "Danh mục" trên thanh điều hướng → thấy mọi danh mục (kể cả đang ẩn) theo thứ tự hiển thị, mỗi dòng có tên, khung giờ, trạng thái ẩn/hiện.
- Owner bấm "Thêm danh mục" → nhập tên, (tùy chọn) khung giờ, ẩn/hiện → lưu → danh sách có danh mục mới.
- Owner bấm "Sửa" → form nạp sẵn → đổi → lưu.
- Owner bật/tắt hiển thị nhanh ngay ở dòng; bấm "Xóa" → xác nhận → xóa.

### Kịch bản chấp nhận
1. Owner mở màn → thấy toàn bộ danh mục theo thứ tự; danh mục ẩn có nhãn "Đang ẩn".
2. Thêm danh mục hợp lệ → thông báo thành công, danh sách làm mới.
3. Tên rỗng hoặc quá 60 ký tự → lỗi dưới ô tên trước khi gửi; tên trùng (422 từ máy chủ) → lỗi dưới đúng ô, giữ dữ liệu.
4. Khung giờ phải nhập đủ cả "từ" và "đến" hoặc để trống cả hai; giờ dạng HH:MM. Giờ bắt đầu lớn hơn giờ kết thúc được chấp nhận và hiển thị kèm chú thích "qua nửa đêm".
5. Sửa và để trống cả hai ô giờ → xóa khung giờ (gửi `null`).
6. Ẩn/hiện nhanh → gọi cập nhật `visible`, dòng đổi trạng thái; lỗi thì báo và giữ trạng thái cũ.
7. Xóa danh mục trống → xác nhận → biến mất khỏi danh sách. Xóa danh mục còn món (409 `category_not_empty`) → thông báo "Danh mục còn món, hãy chuyển hoặc xóa món trước", danh mục còn nguyên.
8. 403/404/mất mạng → thông báo tiếng Việt, không mất dữ liệu form; 404 khi sửa/xóa → làm mới danh sách.
9. Bấm lưu/xóa liên tục → chỉ gửi một yêu cầu.
10. Danh sách có trạng thái tải, rỗng, lỗi tải kèm nút thử lại.
11. Manager/Staff/Kitchen không vào được màn (về trang chính).

### Trường hợp biên
- Dùng tốt ở 390 px, 820 px, ≥ 1280 px; hỗ trợ sáng/tối.

## Yêu cầu chức năng

- **FR-001**: Màn PHẢI liệt kê danh mục (cả ẩn) gồm tên, khung giờ, trạng thái hiển thị, theo thứ tự máy chủ trả về.
- **FR-002**: Màn PHẢI chỉ dành cho Owner (khớp quyền API C-01); mục điều hướng chỉ Owner thấy.
- **FR-003**: Form PHẢI gồm tên (1–60 ký tự), khung giờ từ/đến tùy chọn (HH:MM), ẩn/hiện; kiểm tra sơ bộ cùng quy tắc nghiệp vụ.
- **FR-004**: Lỗi theo trường từ máy chủ (`name`, `time_from`, `time_to`) PHẢI hiện dưới đúng ô; lỗi chung hiện thông báo tiếng Việt.
- **FR-005**: PHẢI có thao tác ẩn/hiện nhanh và xóa có xác nhận; lỗi `category_not_empty` có thông báo riêng.
- **FR-006**: Nút gửi/xóa PHẢI chống bấm nhiều lần.
- **FR-007**: Sau mọi thay đổi, danh sách PHẢI phản ánh dữ liệu mới không cần tải lại trang.

## Tiêu chí thành công

- **SC-001**: Owner thêm một danh mục trong dưới 30 giây.
- **SC-002**: 100% lỗi theo trường từ máy chủ hiện đúng ô.
- **SC-003**: Người không phải Owner không truy cập được màn.
- **SC-004**: Không cuộn ngang ở 390 / 820 / ≥ 1280 px.

## Thực thể chính

- Danh mục: `{id, name, sort, visible, time_from, time_to}` (C-01).

## Giả định

- [Tự chọn] Màn ở `/admin/menu/categories`, mục nav "Danh mục"; mục "Thực đơn" (`/admin/menu`) giữ nguyên cho màn món sau này.
- [Tự chọn] Form mở trong hộp thoại trên màn danh sách, không route riêng (như B-04).
- [Tự chọn] Chỉ Owner (API C-01 yêu cầu Owner), dù nghiệp vụ 4.1 nói chung là "chủ quán".
- [Tự chọn] Kéo thả sắp thứ tự là C-14, ngoài phạm vi; C-02 chỉ hiển thị theo `sort`.
- [Tự chọn] Không hiển thị số món (API C-01 không trả); xóa danh mục còn món dựa vào lỗi 409.

## Ngoài phạm vi

- Kéo thả sắp thứ tự (C-14), quản lý món (C-06…), đổi `sort` thủ công.
