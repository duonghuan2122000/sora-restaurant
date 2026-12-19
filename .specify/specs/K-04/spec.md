# Đặc tả: Bấm chuyển trạng thái + nút Hoàn tác 10 giây

**Mã PBI**: K-04
**Hạng mục lộ trình**: K-04
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

Phạm vi FE, 3 giờ, phụ thuộc K-02 (đã xong), K-03 (hợp đồng API, đã xong). Người dùng: bếp/bar (KDS). Tiêu chí xong theo lộ trình: bấm từng món hoặc cả thẻ chuyển Đang làm → Sẵn sàng; có nút Hoàn tác trong 10 giây (đúng nghiệp vụ "Màn hình bếp (KDS)" mục 6 `docs/nghiep-vu.md`).

## Mô tả tổng quan

Trên màn KDS, nhân viên bếp bấm để báo một món hoặc cả lượt gọi đã nấu xong (Đang làm → Sẵn sàng). Nếu bấm nhầm, họ có 10 giây để hoàn tác về Đang làm.

## Kịch bản & luồng người dùng

### Luồng chính

1. Bếp thấy thẻ lượt gọi trên `/kds` (danh sách món Đang làm của trạm mình).
2. Bếp bấm nút "Sẵn sàng" trên một món → món biến mất khỏi thẻ; hiện thanh Hoàn tác đếm ngược 10 giây.
3. Bếp bấm nút "Sẵn sàng cả thẻ" ở đầu thẻ → mọi món của thẻ (đúng trạm) được chuyển; thẻ biến mất nếu hết món; hiện thanh Hoàn tác 10 giây.
4. Trong 10 giây, bếp bấm "Hoàn tác" → các món vừa chuyển trở lại Đang làm và hiện lại trên bảng KDS.
5. Hết 10 giây, thanh Hoàn tác tự biến mất; món giữ trạng thái Sẵn sàng.

### Kịch bản chấp nhận

1. **Given** thẻ có 2 món Đang làm **When** bấm "Sẵn sàng" ở một món **Then** món đó biến mất, thanh Hoàn tác hiện với 10 giây đếm ngược.
2. **Given** thanh Hoàn tác đang hiện **When** bấm "Hoàn tác" **Then** món được đưa về Đang làm và hiện lại đúng thẻ.
3. **Given** thanh Hoàn tác đang hiện **When** chờ hết 10 giây **Then** thanh biến mất, không gọi API hoàn tác.
4. **Given** bếp bấm "Sẵn sàng cả thẻ" **When** thành công **Then** mọi món của thẻ biến mất và hoàn tác khôi phục cả nhóm món đó.
5. **Given** đang bấm một thao tác **When** bấm lặp nhanh **Then** chỉ gửi một yêu cầu, nút bị khóa trong lúc chờ.

### Trường hợp biên

- Món đã bị thay đổi trạng thái ở máy khác (409/404): hiện thông báo lỗi, đóng thanh Hoàn tác cũ và tải lại bảng.
- Lỗi mạng/máy chủ khi chuyển trạng thái: giữ nguyên thẻ, hiện thông báo lỗi; không mở thanh Hoàn tác.
- Hoàn tác thất bại (hết hạn phía máy chủ, món đã phục vụ, phiên đóng): hiện thông báo lỗi, đóng thanh Hoàn tác, tải lại bảng.
- Bếp thực hiện thao tác mới khi thanh Hoàn tác cũ còn hiện: thanh được thay bằng thao tác mới (mỗi lúc chỉ một cửa sổ hoàn tác).
- Chế độ Gộp món không có nút chuyển trạng thái (món trong chế độ này đến từ nhiều lượt gọi, không có thao tác "cả thẻ").
- Rời màn hình khi thanh Hoàn tác đang hiện: bộ đếm bị hủy, không gọi API thêm.

## Yêu cầu chức năng

- **FR-001**: Người dùng PHẢI bấm được nút "Sẵn sàng" trên từng món để chuyển món đó Đang làm → Sẵn sàng.
- **FR-002**: Người dùng PHẢI bấm được nút "Sẵn sàng cả thẻ" trên mỗi thẻ để chuyển cả lượt gọi sang Sẵn sàng.
- **FR-003**: Sau một thao tác chuyển thành công, hệ thống PHẢI hiện thanh Hoàn tác với bộ đếm 10 giây.
- **FR-004**: Bấm "Hoàn tác" trong 10 giây PHẢI đưa (các) món vừa chuyển trở lại Đang làm và hiện lại trên bảng.
- **FR-005**: Hết 10 giây PHẢI ẩn thanh Hoàn tác, không còn cách hoàn tác thao tác đó.
- **FR-006**: Hệ thống PHẢI khóa nút trong lúc gửi yêu cầu và hiện thông báo lỗi tiếng Việt khi thao tác thất bại; với xung đột trạng thái PHẢI tải lại bảng.
- **FR-007**: Người dùng chỉ thao tác được trên món của trạm mình và chi nhánh đang chọn (đúng như dữ liệu K-03 trả về).

## Tiêu chí thành công

- **SC-001**: Một thao tác chuyển trạng thái hoàn tất từ lúc bấm đến khi thấy kết quả dưới 1 giây trong điều kiện mạng bình thường.
- **SC-002**: 100% thao tác chuyển trạng thái có thể hoàn tác trong vòng 10 giây sau khi bấm.
- **SC-003**: Người dùng nhận biết thao tác đã xong ngay trên bảng (món rời khỏi danh sách) mà không cần tải lại trang.

## Giả định

- Mỗi lúc chỉ có một cửa sổ Hoàn tác cho thao tác gần nhất (chọn phương án ít rủi ro, ít thay đổi nhất).
- Hoàn tác khôi phục đúng các món vừa chuyển trong thao tác đó; xác nhận lại với máy chủ bằng cách tải lại bảng sau khi hoàn tác thành công.
- Bộ đếm 10 giây là thời gian phía giao diện; máy chủ không giới hạn thời gian (theo K-03).
- Lỗi 404/409 khi chuyển/hoàn tác được xử lý như xung đột trạng thái (tải lại bảng).

## Ngoài phạm vi

- Realtime đẩy sự kiện (RT-05); vẫn dùng thăm dò 30 giây của K-02.
- Đổi màu thẻ quá ngưỡng (K-05), chế độ gộp món (K-06).
- Âm thanh, xác nhận hai bước khi chuyển trạng thái.
