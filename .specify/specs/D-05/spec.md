# Đặc tả tính năng: Màn bàn + hộp thoại tạo bàn hàng loạt

**Mã PBI**: D-05
**Hạng mục lộ trình**: D-05
**Ngày tạo**: 2026-12-06
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Quản lý chi nhánh cần một màn hình để xem danh sách bàn của chi nhánh mình (nhóm theo khu vực, kèm trạng thái bật/tắt) và một hộp thoại để tạo nhiều bàn cùng lúc theo dãy tên (ví dụ B01–B20) thay vì nhập từng bàn. Tính năng chỉ là lớp giao diện trên các API bàn đã có (D-03 tạo/liệt kê bàn, D-04 tạo bàn hàng loạt); không thêm quy tắc nghiệp vụ mới ở phía giao diện.

## Kịch bản & luồng người dùng

### Luồng chính

Given Manager đã đăng nhập và đang ở một chi nhánh được giao,
When mở màn "Bàn",
Then thấy danh sách bàn của chi nhánh, nhóm theo khu vực, mỗi bàn có tên, số ghế và trạng thái bật/tắt.

Given Manager đang ở màn "Bàn",
When bấm "Tạo hàng loạt", nhập khu vực, tiền tố (ví dụ `B`), số bắt đầu và số kết thúc, rồi xác nhận,
Then hệ thống gửi yêu cầu tạo một lần cho toàn dãy; khi thành công, danh sách làm mới và hiện các bàn mới.

### Kịch bản chấp nhận

1. **Given** chi nhánh có bàn, **When** mở màn "Bàn", **Then** các bàn hiện đúng nhóm khu vực và đúng tên.
2. **Given** hộp thoại tạo hàng loạt đang mở, **When** nhập số bắt đầu lớn hơn số kết thúc, **Then** nút xác nhận bị vô hiệu và hiện thông báo lỗi ngay tại trường, không gửi yêu cầu.
3. **Given** dãy B01–B20, **When** xác nhận và API báo một số tên trùng (ví dụ B07 đã có), **Then** hộp thoại hiện đúng danh sách tên trùng từ API, không đóng, người dùng sửa và thử lại.
4. **Given** dãy hợp lệ không trùng, **When** xác nhận thành công, **Then** hộp thoại đóng, danh sách hiện đủ 20 bàn mới trong đúng khu vực đã chọn.
5. **Given** đang gửi yêu cầu tạo hàng loạt, **When** người dùng bấm xác nhận lần nữa, **Then** không gửi yêu cầu thứ hai (nút ở trạng thái đang xử lý).
6. **Given** API trả lỗi mạng hoặc lỗi máy chủ, **When** xác nhận, **Then** hiện thông báo lỗi chung, giữ nguyên dữ liệu đã nhập.

### Trường hợp biên

- Dãy quá lớn (trên 50 bàn trong một lần, theo giới hạn của D-04) — chặn ngay tại giao diện.
- Số bắt đầu có số chữ số khác số kết thúc (B9–B12) — tên sinh ra theo đúng quy tắc của API, giao diện không tự đoán.
- Chi nhánh chưa có khu vực nào — màn hiện trạng thái trống và hướng dẫn tạo khu vực trước (không tạo khu vực trong phạm vi này).
- Bàn đang tắt (`active = false`) vẫn hiện trong danh sách, có nhãn "Tắt".
- Người dùng không có quyền (Staff, Kitchen) — không hiện đường dẫn vào màn "Bàn".

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI hiển thị danh sách bàn của chi nhánh đang chọn, nhóm theo khu vực, lấy từ API bàn hiện có.
- **FR-002**: Mỗi bàn trong danh sách PHẢI hiển thị tên, số ghế và trạng thái bật/tắt.
- **FR-003**: Người dùng PHẢI mở được hộp thoại tạo hàng loạt từ màn "Bàn" và chọn khu vực có sẵn.
- **FR-004**: Hộp thoại PHẢI nhận tiền tố, số bắt đầu và số kết thúc; tên bàn sinh ra theo tiền tố + số có hai chữ số (B01…B20). Số ghế và trạng thái dùng mặc định của API (4 ghế, bật).
- **FR-005**: Hộp thoại PHẢI kiểm tra ngay tại giao diện: số bắt đầu ≤ số kết thúc; tổng số bàn không vượt 50; tiền tố không rỗng.
- **FR-006**: Khi API báo tên trùng, hộp thoại PHẢI hiển thị đúng danh sách tên trùng do API trả về và giữ nguyên dữ liệu đã nhập.
- **FR-007**: Khi tạo thành công, hộp thoại PHẢI đóng và danh sách PHẢI làm mới.
- **FR-008**: Nút xác nhận PHẢI ở trạng thái đang xử lý và không cho gửi lặp trong lúc chờ phản hồi.
- **FR-009**: Giá trị tiền và số không đi qua giao diện để quyết định giá; giao diện không tự tính giá hay tạo token QR (việc QR thuộc D-06/D-07).

## Tiêu chí thành công

- **SC-001**: Quản lý chi nhánh tạo 20 bàn theo dãy trong một lần thao tác, không phải nhập từng bàn.
- **SC-002**: Mọi lỗi nhập liệu cơ bản (dãy ngược, ghế không hợp lệ) được báo ngay tại trường trước khi gửi.
- **SC-003**: Khi có tên trùng, người dùng thấy đúng tên bị trùng và có thể sửa và thử lại mà không nhập lại toàn bộ form.

## Thực thể chính

- **Bàn (table)**: thuộc một chi nhánh và một khu vực; có tên, số ghế, trạng thái bật/tắt. Giao diện chỉ đọc và ghi qua API, không lưu dữ liệu riêng.
- **Khu vực (area)**: nhóm bàn trong chi nhánh; giao diện chỉ chọn khu vực có sẵn.

## Giả định

- Chỉ dùng các API đã có: D-03 (`GET /branches/{branch}/tables`, `GET /branches/{branch}/areas`) và D-04 (`POST /branches/{branch}/tables/bulk` với `{area_id, names}`); không cần API mới.
- Route `/admin/tables` đã có mục trong `lib/admin-nav.ts` nhưng chưa có route; D-05 thêm route này, chỉ cho Owner/Manager.
- Màn "Bàn" và hộp thoại nằm trong khu vực quản trị dành cho Owner và Manager, theo mục vai trò của nghiệp vụ.
- Tạo khu vực mới chưa nằm trong phạm vi D-05; người dùng chọn khu vực đã có.
- Bật/tắt bàn, sửa bàn, tải QR và đổi QR không thuộc D-05 (D-07 và các hạng mục sau).
- Tên bàn được sinh theo quy tắc hai chữ số đệm 0 như ví dụ trong nghiệp vụ (B01–B20); số có ba chữ số trở lên không đệm thêm.
- Tên trùng do API báo theo định dạng lỗi chung (`errors.names`) — hộp thoại hiển thị nguyên văn thông báo đó.
- Không có điểm `[CẦN LÀM RÕ]` nào còn lại: các lựa chọn trên được chốt theo giả định để chạy ở chế độ batch.

## Ngoài phạm vi

- Tạo/sửa/xóa khu vực.
- Sửa, tắt, xóa một bàn riêng lẻ.
- Sinh, tải và đổi mã QR (D-06, D-07).
- Sơ đồ bàn trực tiếp cho nhân viên (S-12 và các hạng mục sau).
- Chuyển bàn, gộp bàn.
