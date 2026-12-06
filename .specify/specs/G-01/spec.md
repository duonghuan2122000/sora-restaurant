# Đặc tả tính năng: Khách gọi nhân viên

**Mã PBI**: G-01
**Hạng mục lộ trình**: G-01
**Ngày tạo**: 2026-12-06
**Trạng thái**: Nháp

## Mô tả tổng quan

Khách đang ngồi tại bàn (đã có phiên bàn `open` qua F-02) có thể gửi yêu cầu tới nhân viên ngay trên trang menu: gọi nhân viên, xin thêm vật dụng, hoặc yêu cầu khác kèm ghi chú. Hệ thống ghi nhận yêu cầu, chặn gửi trùng/spam và giới hạn số lượt gửi để tránh lạm dụng.

## Kịch bản & luồng người dùng

### Luồng chính

Khách tại bàn đã quét QR (có token phiên bàn đang `open`) bấm "Gọi nhân viên" trên trang menu → hệ thống tạo một yêu cầu `call_staff` cho bàn đó → yêu cầu hiện ở trạng thái `pending` chờ nhân viên tiếp nhận.

### Kịch bản chấp nhận

1. Khách gửi yêu cầu `call_staff` lần đầu cho phiên bàn đang mở → yêu cầu được tạo, trạng thái `pending`.
2. Khách gửi tiếp yêu cầu `call_staff` khác trong khi yêu cầu `call_staff` trước của bàn đó còn `pending`/`acknowledged` (chưa `resolved`/`cancelled`) → bị từ chối, báo đã có yêu cầu cùng loại đang chờ xử lý.
3. Khách gửi yêu cầu loại `need_item` cho bàn trong khi yêu cầu `call_staff` của bàn đó vẫn đang mở → vẫn được tạo (mỗi **loại** yêu cầu tính riêng, không chặn lẫn nhau).
4. Khách gửi lại yêu cầu cùng loại trong vòng 30 giây kể từ yêu cầu gần nhất của loại đó cho bàn (kể cả yêu cầu trước đã được xử lý xong) → bị từ chối, báo chờ thêm trước khi gửi lại.
5. Khách gửi vượt quá số lượt cho phép trong một khoảng thời gian ngắn (rate limit chung theo phiên) → bị từ chối, báo thử lại sau.
6. Khách gửi yêu cầu khi phiên bàn đã `closed` (bàn đã đóng) hoặc token phiên không hợp lệ → bị từ chối, báo không còn hiệu lực.
7. Khách gửi yêu cầu kèm ghi chú (note) → ghi chú được lưu lại cùng yêu cầu để nhân viên đọc.

### Trường hợp biên

- Nhiều người cùng bàn bấm gọi nhân viên gần như đồng thời → chỉ một yêu cầu cùng loại được tạo (chặn trùng theo bàn + loại, không phải theo người).
- Ghi chú quá dài hoặc rỗng → ghi chú là tùy chọn; nếu có, giới hạn độ dài hợp lý để tránh lạm dụng.
- Loại yêu cầu không hợp lệ (ngoài `call_staff` / `need_item` / `other`) → bị từ chối với lỗi rõ ràng.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho khách tạo yêu cầu gửi tới nhân viên cho bàn của phiên đang `open`, với một trong các loại: gọi nhân viên, xin vật dụng, yêu cầu khác; kèm ghi chú tùy chọn.
- **FR-002**: Hệ thống PHẢI từ chối tạo yêu cầu nếu bàn đó đã có một yêu cầu **cùng loại** chưa được xử lý xong (còn `pending` hoặc `acknowledged`) — mỗi loại chỉ một yêu cầu mở trên một bàn tại một thời điểm.
- **FR-003**: Hệ thống PHẢI từ chối yêu cầu nếu cùng loại đã được gửi cho bàn đó trong vòng 30 giây gần nhất, để chống spam.
- **FR-004**: Hệ thống PHẢI áp dụng giới hạn số lượt gửi (rate limit) theo phiên bàn trong một khung thời gian, độc lập với quy tắc chống trùng/chống spam ở trên, để chặn lạm dụng diện rộng (ví dụ gửi dồn nhiều loại liên tục).
- **FR-005**: Hệ thống PHẢI từ chối yêu cầu nếu phiên bàn không tồn tại, token không hợp lệ, hoặc phiên đã `closed`.
- **FR-006**: Hệ thống PHẢI trả lỗi rõ ràng, có mã lỗi riêng cho từng trường hợp từ chối (trùng loại đang mở, chống spam 30 giây, vượt rate limit, phiên không hợp lệ/đã đóng).
- **FR-007**: Hệ thống PHẢI lưu lại người/thời điểm xử lý yêu cầu (`handled_by`) để làm nền cho bước xử lý của nhân viên ở hạng mục khác (G-03); phạm vi G-01 chỉ tạo yêu cầu, không bao gồm API nhân viên xử lý.

## Tiêu chí thành công

- **SC-001**: Khách gửi yêu cầu hợp lệ nhận phản hồi thành công trong thời gian thực (dưới 1 giây xử lý phía server, chưa tính mạng).
- **SC-002**: 100% yêu cầu trùng loại đang mở, gửi lại trong 30 giây, hoặc vượt rate limit đều bị từ chối với thông báo cụ thể, không tạo bản ghi trùng.
- **SC-003**: Không có trường hợp hai yêu cầu cùng loại, cùng bàn, cùng ở trạng thái mở tồn tại đồng thời trong hệ thống (kể cả khi gửi đồng thời).

## Thực thể chính

- **Yêu cầu gửi nhân viên (service request)**: gắn với phiên bàn, có loại (`call_staff` / `need_item` / `other`), ghi chú tùy chọn, trạng thái (`pending` ban đầu; xử lý tiếp ở G-03), thời điểm tạo, người/thời điểm xử lý (dùng ở G-03).

## Giả định

- "Mỗi loại 1 yêu cầu mở/bàn" (theo tiêu chí xong của lộ trình) được hiểu là tính theo **bàn** (table), không phải theo phiên (session): nếu bàn đóng phiên rồi mở phiên mới ngay sau, yêu cầu cũ của phiên trước coi như không còn liên quan vì phiên đã đóng; thực tế chặn trùng áp dụng trên các yêu cầu còn mở thuộc phiên đang `open` hiện tại của bàn — vì tại một thời điểm một bàn chỉ có tối đa một phiên `open` (theo F-01), hai cách hiểu cho cùng kết quả trong vận hành bình thường.
- Khoảng rate limit chung (FR-004) chọn mức mặc định hợp lý (ví dụ tối đa vài lượt gửi mỗi phút theo phiên) vì lộ trình không nêu số cụ thể; số liệu cụ thể do kỹ thuật quyết định ở bước plan, không ảnh hưởng tới trải nghiệm chính.
- Trạng thái `resolved` / `acknowledged` / `cancelled` của yêu cầu được nhân viên cập nhật ở hạng mục G-03 (ngoài phạm vi G-01); G-01 chỉ cần định nghĩa đủ cột `status` để G-03 dùng tiếp, giá trị khởi tạo là `pending`.
- Khách không đăng nhập, không có định danh người dùng — chặn trùng/chống spam tính theo bàn (qua phiên), không theo thiết bị hay người.

## Ngoài phạm vi

- API/UI cho nhân viên xem và xử lý yêu cầu (G-03).
- Nút gọi nhân viên trên giao diện khách (G-02).
- Thông báo thời gian thực (broadcast) tới nhân viên khi có yêu cầu mới (thuộc làn RT, không bắt buộc trong G-01).
