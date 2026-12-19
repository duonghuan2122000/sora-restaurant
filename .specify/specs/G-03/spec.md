# Đặc tả tính năng: Nhân viên xử lý yêu cầu

**Mã PBI**: G-03
**Hạng mục lộ trình**: G-03
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Nhân viên phục vụ của chi nhánh xem các yêu cầu khách đã gửi (gọi phục vụ, xin thêm đá/khăn/chén, yêu cầu khác) đang mở trên các bàn của chi nhánh, tiếp nhận và hoàn tất xử lý. Khi nhân viên xử lý, hệ thống ghi lại ai đã xử lý (`handled_by`) và thời điểm xử lý. Trên sơ đồ bàn, bàn nào còn yêu cầu chờ tiếp nhận sẽ nhấp nháy để nhân viên nhận biết ngay.

## Kịch bản & luồng người dùng

### Luồng chính

- **Given** khách tại bàn B01 gửi yêu cầu "Gọi phục vụ" (trạng thái chờ xử lý) và nhân viên đã đăng nhập, làm việc tại chi nhánh đó
- **When** nhân viên mở danh sách yêu cầu của chi nhánh
- **Then** thấy yêu cầu của bàn B01 (tên bàn, loại yêu cầu, ghi chú, giờ gửi), xếp yêu cầu cũ nhất lên đầu; trên sơ đồ bàn, bàn B01 đang ở trạng thái "Gọi nhân viên" và nhấp nháy.
- **When** nhân viên bấm "Tiếp nhận" rồi sau đó bấm "Xử lý xong"
- **Then** yêu cầu lần lượt chuyển sang "Đã tiếp nhận" rồi "Đã xử lý"; hệ thống lưu người xử lý và thời điểm; yêu cầu đã xử lý biến mất khỏi danh sách đang mở; bàn B01 thôi nhấp nháy trên sơ đồ khi không còn yêu cầu nào đang chờ tiếp nhận.

### Kịch bản chấp nhận

1. **Given** chi nhánh có yêu cầu đang chờ xử lý ở 2 bàn, **When** nhân viên mở danh sách yêu cầu, **Then** thấy đủ các yêu cầu đang mở của các bàn thuộc chi nhánh trong các phiên đang mở, không thấy yêu cầu của chi nhánh khác hay của phiên đã đóng, và yêu cầu gửi sớm hơn đứng trước.
2. **Given** yêu cầu đang "Chờ xử lý", **When** nhân viên bấm "Tiếp nhận", **Then** yêu cầu chuyển sang "Đã tiếp nhận", ghi lại đúng nhân viên đó là người xử lý và thời điểm tiếp nhận.
3. **Given** yêu cầu đang "Chờ xử lý" hoặc "Đã tiếp nhận", **When** nhân viên bấm "Xử lý xong", **Then** yêu cầu chuyển sang "Đã xử lý", ghi lại người xử lý và thời điểm xử lý, yêu cầu không còn trong danh sách đang mở.
4. **Given** yêu cầu đã được đồng nghiệp xử lý xong (hoặc không còn chờ xử lý), **When** nhân viên khác bấm "Tiếp nhận" trên yêu cầu đó, **Then** thao tác bị từ chối với thông báo rõ ràng và danh sách được làm mới; người xử lý đã ghi trước đó không bị ghi đè.
5. **Given** hai nhân viên bấm xử lý cùng một yêu cầu gần như đồng thời, **When** cả hai gửi thao tác, **Then** chỉ một người thành công, người còn lại nhận thông báo yêu cầu đã được xử lý; chỉ một người được ghi là người xử lý.
6. **Given** nhân viên thuộc chi nhánh khác hoặc tài khoản bếp, **When** gọi danh sách hoặc thao tác xử lý yêu cầu của chi nhánh không được giao, **Then** bị từ chối (không có quyền với bếp, không tìm thấy với yêu cầu của chi nhánh khác).
7. **Given** yêu cầu thuộc phiên bàn đã đóng, **When** nhân viên thao tác xử lý yêu cầu đó, **Then** bị từ chối và báo phiên bàn đã đóng.
8. **Given** bàn đang có yêu cầu "Chờ xử lý", **When** nhân viên xem sơ đồ bàn, **Then** bàn ở trạng thái "Gọi nhân viên" và nhấp nháy; sau khi yêu cầu được tiếp nhận hoặc xử lý xong (không còn yêu cầu chờ xử lý), bàn không còn nhấp nháy.
9. **Given** danh sách yêu cầu đang trống, **When** nhân viên mở màn, **Then** hiện thông báo không có yêu cầu nào; nếu tải lỗi thì hiện lỗi và nút thử lại.
10. **Given** chi nhánh có nhiều loại yêu cầu khác nhau (gọi phục vụ, xin vật dụng, khác có ghi chú), **When** nhân viên xem danh sách, **Then** mỗi yêu cầu hiện đúng loại bằng tiếng Việt và ghi chú (nếu có).

### Trường hợp biên

- Chưa chọn chi nhánh làm việc → màn hình nhắc chọn chi nhánh ở thanh trên, không gọi dữ liệu.
- Ghi chú rỗng → không hiển thị dòng ghi chú.
- Yêu cầu "Đã tiếp nhận" vẫn hiện trong danh sách đang mở (để nhân viên hoàn tất) nhưng bàn không còn bị tính là đang gọi nhân viên.
- Danh sách cập nhật định kỳ hoặc khi nhân viên bấm làm mới; thông báo thời gian thực nằm ở hạng mục khác (RT-11).
- Nhiều yêu cầu cùng lúc trên một bàn → danh sách hiện từng yêu cầu theo thứ tự gửi; bàn chỉ thôi nhấp nháy khi không còn yêu cầu "Chờ xử lý".

## Yêu cầu chức năng

- **FR-001**: Nhân viên phục vụ (Owner/Manager/Staff được giao chi nhánh) PHẢI xem được danh sách yêu cầu đang mở (chờ xử lý, đã tiếp nhận) thuộc các phiên đang mở của chi nhánh, xếp cũ nhất trước, kèm tên bàn, loại yêu cầu, ghi chú, thời điểm gửi, trạng thái và người xử lý (nếu có).
- **FR-002**: Hệ thống PHẢI cho phép nhân viên tiếp nhận một yêu cầu đang "Chờ xử lý" → "Đã tiếp nhận", ghi `handled_by` là nhân viên thực hiện và thời điểm xử lý.
- **FR-003**: Hệ thống PHẢI cho phép nhân viên hoàn tất một yêu cầu đang "Chờ xử lý" hoặc "Đã tiếp nhận" → "Đã xử lý", ghi `handled_by` là nhân viên thực hiện và thời điểm xử lý.
- **FR-004**: Hệ thống PHẢI từ chối thao tác trên yêu cầu không còn ở trạng thái phù hợp (đã xử lý, đã hủy, hoặc đã tiếp nhận khi bấm tiếp nhận lại) bằng lỗi rõ ràng, không ghi đè người xử lý cũ.
- **FR-005**: Hệ thống PHẢI giới hạn theo chi nhánh và vai trò: người không được giao chi nhánh bị từ chối; yêu cầu của chi nhánh khác trả không tìm thấy; tài khoản bếp không được truy cập.
- **FR-006**: Hệ thống PHẢI từ chối thao tác trên yêu cầu thuộc phiên bàn đã đóng bằng lỗi rõ ràng và không liệt kê các yêu cầu đó trong danh sách đang mở.
- **FR-007**: Hệ thống PHẢI bảo đảm hai nhân viên xử lý đồng thời cùng một yêu cầu chỉ một người thành công và người đó là người được ghi vào `handled_by`.
- **FR-008**: Giao diện nhân viên PHẢI cho xem danh sách yêu cầu đang mở của chi nhánh, có nút tiếp nhận và xử lý xong cho từng yêu cầu, có trạng thái rỗng, trạng thái lỗi kèm nút thử lại, và cập nhật danh sách sau mỗi thao tác.
- **FR-009**: Trên sơ đồ bàn, bàn có ít nhất một yêu cầu "Chờ xử lý" PHẢI hiển thị ở trạng thái "Gọi nhân viên" và nhấp nháy; bàn thôi nhấp nháy khi không còn yêu cầu "Chờ xử lý".

## Tiêu chí thành công

- **SC-001**: Nhân viên hoàn tất xử lý một yêu cầu (từ lúc mở danh sách đến khi bấm xử lý xong) trong dưới 15 giây.
- **SC-002**: 100% yêu cầu được xử lý có ghi lại người xử lý và thời điểm xử lý; không có trường hợp người xử lý bị ghi đè sau khi yêu cầu đã hoàn tất.
- **SC-003**: 100% trường hợp hai người xử lý đồng thời cùng yêu cầu chỉ có một thao tác thành công.
- **SC-004**: Trên sơ đồ bàn, 100% bàn có yêu cầu "Chờ xử lý" nhấp nháy và hết nhấp nháy ngay khi không còn yêu cầu "Chờ xử lý".

## Thực thể chính

- **Yêu cầu gửi nhân viên (service request)**: gắn với phiên bàn, có loại (`call_staff`, `need_item`, `other`), ghi chú tùy chọn, trạng thái (`pending` → `acknowledged` → `resolved`; `cancelled` không dùng trong hạng mục này), thời điểm tạo, người xử lý (`handled_by`) và thời điểm xử lý (`handled_at`).

## Giả định

- Luồng xử lý gồm hai bước tùy chọn: "Tiếp nhận" (`pending` → `acknowledged`) rồi "Xử lý xong" (`acknowledged` → `resolved`); nhân viên được phép bấm "Xử lý xong" trực tiếp từ `pending` (bỏ qua bước tiếp nhận).
- Người xử lý (`handled_by`) được ghi ở thao tác thành công gần nhất (tiếp nhận hoặc xử lý xong); thao tác xử lý xong sẽ cập nhật `handled_by` thành người hoàn tất.
- Bàn được xem là "đang gọi nhân viên" (và nhấp nháy) khi còn yêu cầu trạng thái `pending`; khi nhân viên đã tiếp nhận, bàn không còn nhấp nháy dù yêu cầu vẫn còn trong danh sách đang mở.
- Danh sách đang mở chỉ gồm yêu cầu của các phiên bàn đang mở (`open`) thuộc chi nhánh; yêu cầu của phiên đã đóng không hiện và không xử lý được.
- Chưa có thông báo thời gian thực trong hạng mục này; giao diện tự làm mới định kỳ và có thể làm mới ngay sau thao tác.
- Thông báo lỗi hiển thị bằng tiếng Việt thân thiện ở giao diện, ánh xạ theo mã lỗi trả về.

## Ngoài phạm vi

- Thông báo thời gian thực (âm thanh, đẩy sự kiện tới nhân viên) — thuộc RT-11.
- Khách theo dõi trạng thái yêu cầu đã gửi hay hủy yêu cầu từ phía khách.
- Nhân viên hủy yêu cầu, báo cáo thống kê yêu cầu, tự động hủy yêu cầu khi đóng bàn.
