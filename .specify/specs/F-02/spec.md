# Đặc tả tính năng: Quét QR mở hoặc tham gia phiên bàn

**Mã PBI**: F-02
**Hạng mục lộ trình**: F-02
**Ngày tạo**: 2026-12-06
**Trạng thái**: Đã duyệt (tự chọn các điểm làm rõ, xem Giả định)

## Mô tả tổng quan

Khi khách quét mã QR dán tại bàn, hệ thống phải kiểm tra mã QR còn hiệu lực và chi nhánh đang hoạt động, rồi mở một phiên gọi món mới cho bàn đó hoặc cho khách tham gia phiên đang mở (nếu bàn đã có khách khác đang ngồi). Đây là bước đầu tiên của toàn bộ luồng khách (mục 3.1 docs/nghiep-vu.md), chỉ gồm phần kiểm tra & mở/tham gia phiên ở backend; hiển thị menu, giỏ hàng, trang lỗi ở FE là các hạng mục khác (F-03 trở đi).

## Kịch bản & luồng người dùng

### Luồng chính
- Khách quét QR tại bàn chưa có ai → hệ thống xác nhận QR hợp lệ, chi nhánh đang hoạt động, bàn đang bật → tạo phiên mới (status `open`) → trả về thông tin chi nhánh, bàn và phiên để FE vào menu.
- Khách thứ hai cùng bàn quét lại QR trong khi phiên vẫn mở → hệ thống trả về đúng phiên đang mở đó (không tạo phiên mới), để cả bàn gọi chung.

### Kịch bản chấp nhận
1. Bàn đang bật, chưa có phiên mở, chi nhánh đang hoạt động → tạo phiên mới, `status = open`, `opened_at` = thời điểm quét; trả về mã phiên mới, không trùng với mã phiên đã tồn tại.
2. Bàn đang có một phiên `open` → quét lại cùng mã QR → trả về đúng phiên đang mở (cùng mã phiên), không tạo thêm phiên thứ hai.
3. Hai khách quét gần như đồng thời khi bàn chưa có phiên → chỉ một phiên `open` duy nhất được tạo, người quét sau tham gia đúng phiên đó (không tạo hai phiên cho một bàn).
4. Mã QR sai hoặc không tồn tại → hệ thống trả lỗi riêng cho trường hợp này, không tạo phiên, không lộ thông tin bàn/chi nhánh nào tồn tại.
5. Bàn tồn tại nhưng đang bị tắt (`active = false`) → trả lỗi riêng cho trường hợp bàn tắt, không tạo phiên.
6. Chi nhánh của bàn đang tạm đóng hoặc đã đóng hẳn (`status` khác `active`) → trả lỗi riêng cho trường hợp chi nhánh không hoạt động, không tạo phiên, dù mã QR và bàn hợp lệ.
7. Bàn có phiên đã `closed` (khách trước đã rời, nhân viên đã đóng bàn) → quét QR tạo phiên `open` mới, không dùng lại phiên cũ (BR-06).
8. QR của một bàn ở chi nhánh A bị đem dùng tại chi nhánh B (ví dụ chụp ảnh lại) → hệ thống vẫn xác định đúng chi nhánh A theo mã QR, không suy diễn theo nơi quét (BR-15).

### Trường hợp biên
- Chi nhánh đang tạm đóng nhưng bàn vẫn mở sẵn (chưa kịp đổi) → vẫn báo lỗi chi nhánh không hoạt động, vì chi nhánh là điều kiện bắt buộc trước.
- Bàn đang bật nhưng chi nhánh đang hoạt động ngoài giờ mở cửa → vẫn mở/tham gia phiên bình thường (chỉ khóa nút gọi món, không khóa việc mở phiên/xem menu — thuộc phạm vi B-05/F-13, không phải F-02).
- Gọi lại nhiều lần liên tiếp với cùng mã QR hợp lệ trong khi phiên vẫn mở → luôn trả về cùng một phiên, không sinh thêm dữ liệu dư.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI nhận một mã QR (token bàn) và xác định đúng bàn, đúng chi nhánh gắn với mã đó, không dựa vào bất kỳ thông tin vị trí/chi nhánh nào khác do client gửi lên (BR-15).
- **FR-002**: Mã QR không khớp bàn nào đang tồn tại PHẢI bị từ chối với mã lỗi riêng cho "mã QR sai", không tạo hoặc lộ thông tin phiên.
- **FR-003**: Bàn tồn tại nhưng đang tắt (`active = false`) PHẢI bị từ chối với mã lỗi riêng cho "bàn tắt".
- **FR-004**: Chi nhánh của bàn không ở trạng thái hoạt động (`status` khác `active`, gồm tạm đóng và đã đóng hẳn) PHẢI bị từ chối với mã lỗi riêng cho "chi nhánh không hoạt động", kể cả khi mã QR và bàn hợp lệ.
- **FR-005**: Khi mọi điều kiện trên đều đạt, nếu bàn chưa có phiên nào đang `open`, hệ thống PHẢI tạo một phiên mới với mã phiên ngẫu nhiên, không đoán được, duy nhất trong hệ thống.
- **FR-006**: Khi bàn đã có một phiên đang `open`, hệ thống PHẢI trả về đúng phiên đó cho người quét, không tạo phiên thứ hai cho cùng bàn tại cùng thời điểm (kể cả khi nhiều yêu cầu đến gần như đồng thời).
- **FR-007**: Hệ thống PHẢI trả về thông tin đủ để FE vào thẳng menu: mã chi nhánh/tên chi nhánh, tên bàn, mã phiên (token) và trạng thái phiên.
- **FR-008**: Các mã lỗi của ba trường hợp ở FR-002, FR-003, FR-004 PHẢI khác nhau để FE hiển thị đúng thông báo cho từng trường hợp.

## Tiêu chí thành công

- **SC-001**: 100% kịch bản chấp nhận 1–8 có test tự động qua.
- **SC-002**: Quét lại một mã QR hợp lệ nhiều lần liên tiếp trong khi phiên còn mở không bao giờ sinh ra phiên thứ hai cho cùng một bàn.
- **SC-003**: Ba trường hợp lỗi (mã QR sai, bàn tắt, chi nhánh không hoạt động) luôn trả về ba mã lỗi khác nhau, ổn định để FE phân nhánh xử lý.

## Thực thể chính

- **Bàn**: mã QR, trạng thái bật/tắt, thuộc một chi nhánh.
- **Phiên bàn (table session)**: mã phiên, trạng thái (`open`/`closed`/`void`), thời điểm mở, thuộc một bàn và chi nhánh.
- **Chi nhánh**: trạng thái hoạt động (`active`/`paused`/`closed`).

## Giả định

- "Chi nhánh không hoạt động" gộp chung hai trạng thái `paused` và `closed` vào một mã lỗi, vì từ góc nhìn khách quét QR cả hai đều nghĩa là không vào được menu lúc này; nhân viên/Owner phân biệt rõ hai trạng thái ở trang quản trị (ngoài phạm vi F-02).
- Phiên `void` (nếu có, ví dụ nhân viên hủy nhầm) được coi như không có phiên mở — quét QR vẫn tạo phiên mới, không khác gì phiên `closed`.
- Không giới hạn số lần quét lại của cùng một khách trong lúc phiên còn mở (không rate limit ở F-02; rate limit thuộc các hạng mục có nhắc rõ trong lộ trình, ví dụ G-01, H-03).
- Gộp bàn (nhiều bàn chung một phiên) không thuộc phạm vi F-02, để lại cho hạng mục quản lý phiên/bàn riêng.

## Ngoài phạm vi

- Hiển thị trang lỗi thân thiện và khởi tạo phiên ở FE (F-03).
- Khóa nút gọi món ngoài giờ mở cửa (B-05 đã có, hiển thị ở F-13).
- Đóng bàn, gộp bàn, lịch sử phiên.
