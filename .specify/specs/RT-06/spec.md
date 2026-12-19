# Đặc tả tính năng: Kênh `session.{token}` — trạng thái món

**Mã PBI**: RT-06
**Hạng mục lộ trình**: RT-06
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Khi nhân viên hoặc bếp thay đổi trạng thái món (xác nhận, làm xong, hoàn tác, phục vụ, hủy), khách đang mở trang "Đơn của bàn" phải thấy trạng thái mới ngay mà không cần tải lại trang. Hệ thống phát sự kiện trạng thái món lên kênh công khai `session.{token}` của đúng phiên bàn, và trang "Đơn của bàn" nghe kênh đó để cập nhật.

## Kịch bản & luồng người dùng

### Luồng chính

Khách tại bàn mở trang "Đơn của bàn" (H-07) — trang đăng ký nghe kênh `session.{token}` của phiên hiện tại. Khi nhân viên xác nhận lượt gọi, bếp đánh dấu món xong, nhân viên bưng ra bàn hoặc hủy món (kể cả khách tự hủy món Chờ xác nhận), hệ thống phát sự kiện trạng thái lên kênh của phiên đó; trang cập nhật ngay trạng thái món, nút Hủy và tổng tham khảo.

### Kịch bản chấp nhận

1. **Given** khách đang mở trang "Đơn của bàn" của phiên `S`, **When** nhân viên xác nhận lượt gọi (món Chờ xác nhận → Đang làm), **Then** trang đổi trạng thái món sang "Đang làm", ẩn nút Hủy của món đó, trong vòng dưới 2 giây và không cần tải lại trang.
2. **Given** món đang "Đang làm", **When** bếp đánh dấu xong (→ Sẵn sàng), **Then** trang đổi sang "Sẵn sàng".
3. **Given** món "Sẵn sàng", **When** bếp hoàn tác (→ Đang làm), **Then** trang đổi lại "Đang làm".
4. **Given** món "Sẵn sàng", **When** nhân viên đánh dấu đã phục vụ (→ Đã phục vụ), **Then** trang đổi sang "Đã phục vụ".
5. **Given** món Chờ xác nhận hoặc Đang làm, **When** nhân viên hủy món (có thể kèm lý do theo BR-09), **Then** trang đổi sang "Đã hủy", hiện lý do hủy (nếu có), gạch ngang món và trừ món khỏi tổng tham khảo.
6. **Given** món Chờ xác nhận, **When** khách (cùng bàn hoặc chính người đó) tự hủy món, **Then** mọi trang "Đơn của bàn" đang mở của phiên đó đổi sang "Đã hủy" và cập nhật tổng.
7. **Given** khách đang mở trang của phiên `S`, **When** sự kiện trạng thái món của phiên `S'` khác được phát, **Then** trang của phiên `S` không nhận/không thay đổi gì.
8. **Given** thao tác đổi trạng thái bị từ chối (409/403/422/404), **Then** không có sự kiện nào được phát.
9. **Given** khách đang xem trang, **When** mất kết nối realtime, **Then** hiện "Mất kết nối"; khi nối lại, trang tự tải lại đơn để đồng bộ (BR-12).
10. **Given** khách rời trang "Đơn của bàn", **Then** trang rời kênh `session.{token}` (và đóng kết nối nếu không còn màn nào dùng).

### Trường hợp biên

- Sự kiện đến cho món không có trong danh sách đang hiển thị (dữ liệu cũ, hoặc món vừa tạo sau lần tải gần nhất): bỏ qua an toàn, không lỗi.
- Một lượt gọi có nhiều món được xác nhận/xong cùng lúc: mỗi món có trạng thái mới đúng; thứ tự xử lý bất kỳ vẫn cho kết quả cuối đúng.
- Sự kiện trùng lặp hoặc đến sau khi trang đã tự tải lại (đã có trạng thái mới hơn): áp dụng lại cùng trạng thái không đổi kết quả (tổng không bị trừ hai lần).
- Sự kiện đến khi trang đã chuyển sang trạng thái "Cảm ơn quý khách" (phiên đã đóng): bỏ qua, không làm mất màn cảm ơn.
- Phiên không tồn tại/đã đóng khi thao tác của nhân viên: thao tác lỗi → không phát sự kiện.
- Token phiên không xuất hiện trong nội dung sự kiện (chỉ dùng làm tên kênh).

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI phát sự kiện ngay khi trạng thái một món được ghi nhận thay đổi, cho mọi chuyển trạng thái hợp lệ: Chờ xác nhận → Đang làm (xác nhận lượt gọi), Đang làm → Sẵn sàng (bếp xong), Sẵn sàng → Đang làm (hoàn tác), Sẵn sàng → Đã phục vụ, Chờ xác nhận/Đang làm → Đã hủy (nhân viên hủy, khách tự hủy).
- **FR-002**: Sự kiện PHẢI được phát lên kênh công khai `session.{token}` của đúng phiên chứa món (không phát lên phiên khác), kèm mã món, mã lượt gọi, trạng thái mới và lý do hủy (nếu có); không chứa token phiên trong nội dung.
- **FR-003**: Sự kiện PHẢI được gửi đi tức thời, không phụ thuộc tiến trình chạy nền, và PHẢI chỉ phát sau khi thay đổi dữ liệu đã được commit; thao tác thất bại/bị từ chối không phát sự kiện.
- **FR-004**: Trang "Đơn của bàn" PHẢI nghe kênh `session.{token}` khi mở, rời kênh khi rời trang, và cập nhật ngay trạng thái món, nút Hủy (chỉ còn với món Chờ xác nhận), lý do hủy và tổng tham khảo (không tính món hủy) từ nội dung sự kiện mà không cần tải lại trang.
- **FR-005**: Trang "Đơn của bàn" PHẢI bỏ qua an toàn sự kiện cho món không có trong dữ liệu đang hiển thị, sự kiện trùng lặp và sự kiện đến khi phiên đã đóng; xử lý lại sự kiện phải cho cùng kết quả (không trừ tổng hai lần).
- **FR-006**: Trang "Đơn của bàn" PHẢI hiện "Mất kết nối" khi mất kết nối realtime và tự tải lại đơn khi nối lại (BR-12).
- **FR-007**: Kênh `session.{token}` là kênh công khai, khách không cần đăng nhập vẫn nghe được; mọi sự kiện trạng thái món của phiên chỉ đi qua kênh này.
- **FR-008**: Hệ thống PHẢI có kiểm thử tự động phía máy chủ (sự kiện phát đúng kênh/payload cho từng loại chuyển trạng thái, không phát khi lỗi) và phía giao diện (cập nhật trạng thái, tổng, nút Hủy, bỏ qua sự kiện lạ, rời kênh, banner/đồng bộ lại).

## Tiêu chí thành công

- **SC-001**: Khách đang mở trang "Đơn của bàn" thấy trạng thái món mới trong vòng dưới 2 giây sau khi nhân viên/bếp thao tác, không cần tải lại trang.
- **SC-002**: 100% các chuyển trạng thái món hợp lệ phát đúng một sự kiện lên đúng kênh của phiên chứa món; 0% thao tác thất bại phát sự kiện.
- **SC-003**: Tổng tham khảo trên trang luôn khớp với tổng khi tải lại (không tính món hủy), kể cả khi sự kiện trùng lặp.
- **SC-004**: Hạng mục hoàn thành trong 2 giờ làm việc.

## Thực thể chính

- **Trạng thái món trong lượt gọi**: Chờ xác nhận (`pending`), Đang làm (`cooking`), Sẵn sàng (`ready`), Đã phục vụ (`served`), Đã hủy (`cancelled`, kèm lý do hủy).
- **Sự kiện trạng thái món**: mã món, mã lượt gọi, trạng thái mới, lý do hủy (tùy chọn); gắn với phiên bàn qua token để chọn kênh phát.

## Giả định

- Theo `docs/yeu-cau-phi-chuc-nang.md` mục 1.4: kênh `session.{token}` là kênh công khai, token phiên ngẫu nhiên không đoán được; payload không cần chứa token.
- Sự kiện đặt tên trần `OrderItemStatusChanged`; phía giao diện nghe với tiền tố dấu chấm (`.OrderItemStatusChanged`) theo kết luận N-04.
- Gửi tức thời (`immediately`) theo kết luận N-03 cho sự kiện cần đẩy ngay, bảo đảm dưới 2 giây mà không phụ thuộc tiến trình chạy nền.
- Tạo lượt gọi mới của người khác cùng bàn không thuộc hạng mục này (trang đã tự tải lại khi mở và khi nối lại realtime).
- Hủy hàng loạt món khi đóng bàn không thuộc hạng mục này (trang chuyển sang "Cảm ơn quý khách" nhờ kênh đóng bàn của RT-07).
- Không thêm bảng/cột dữ liệu mới, không đổi hợp đồng API hiện có.

## Ngoài phạm vi

- Sự kiện đóng bàn, chuyển bàn, mở lại phiên — thuộc RT-07.
- Kênh `branch.{id}.menu` (hết món, đổi giá) — thuộc RT-08.
- Thông báo âm thanh, đẩy thông báo hệ điều hành hay danh sách thông báo trong ứng dụng.
- Đồng bộ lại dữ liệu cho các màn khác — do từng màn tự gắn RT-12.
