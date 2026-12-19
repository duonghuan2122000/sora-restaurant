# Đặc tả tính năng: Sự kiện đã xác nhận / hủy món → KDS

**Mã PBI**: RT-05
**Hạng mục lộ trình**: RT-05
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Khi nhân viên xác nhận một lượt gọi (hoặc chi nhánh bật Tự động xác nhận), các món chuyển sang Đang làm và phải hiện trên màn hình bếp (KDS) của chi nhánh gần như ngay lập tức; khi một món bị hủy, nó cũng phải biến mất khỏi KDS ngay. Hiện KDS chỉ tự thăm dò mỗi 30 giây. Hạng mục này phát sự kiện thời gian thực lên kênh riêng tư `branch.{id}.kitchen` và cho KDS nghe kênh đó để tự tải lại danh sách, không cần tải lại trang.

## Kịch bản & luồng người dùng

### Luồng chính

Nhân viên bấm xác nhận lượt gọi (hoặc đơn được tạo với Tự động xác nhận) → hệ thống lưu trạng thái và phát sự kiện "lượt gọi đã xác nhận" lên kênh bếp của chi nhánh → mọi màn KDS đang mở của chi nhánh nhận sự kiện và tải lại danh sách món Đang làm của trạm mình, thẻ mới xuất hiện. Tương tự, khi món bị hủy (Manager/Owner hủy món Đang làm, hoặc khách/nhân viên hủy món Chờ xác nhận) → phát sự kiện "món bị hủy" → KDS chi nhánh tải lại danh sách, món đã hủy không còn trên thẻ.

### Kịch bản chấp nhận

1. **Given** KDS của chi nhánh A đang mở, **When** nhân viên xác nhận một lượt gọi của chi nhánh A thành công, **Then** KDS chi nhánh A nhận sự kiện và tải lại danh sách, thẻ của lượt gọi mới xuất hiện mà không cần tải lại trang.
2. **Given** chi nhánh A bật Tự động xác nhận, **When** khách gửi đơn mới thành công, **Then** KDS chi nhánh A nhận sự kiện "lượt gọi đã xác nhận" và tải lại danh sách.
3. **Given** một món Đang làm trên KDS chi nhánh A, **When** Manager/Owner hủy món đó thành công, **Then** KDS chi nhánh A nhận sự kiện "món bị hủy" và tải lại danh sách; món biến mất khỏi thẻ.
4. **Given** khách tự hủy một món Chờ xác nhận của chi nhánh A, **When** hủy thành công, **Then** KDS chi nhánh A cũng nhận sự kiện "món bị hủy" (tải lại, hiển thị không đổi vì món chưa từng lên KDS).
5. **Given** KDS chi nhánh B đang mở, **When** chi nhánh A xác nhận hoặc hủy món, **Then** KDS chi nhánh B không nhận sự kiện của chi nhánh A.
6. **Given** thao tác xác nhận hoặc hủy thất bại (sai quyền, sai chi nhánh, xung đột trạng thái, dữ liệu không hợp lệ), **When** yêu cầu bị từ chối, **Then** không có sự kiện nào được phát.
7. **Given** KDS đang ở trạm Bar của Manager, **When** nhận sự kiện, **Then** KDS tải lại đúng danh sách món của trạm đang chọn (Bar), không đổi trạm.
8. **Given** KDS mất kết nối realtime, **Then** hiện banner "Mất kết nối"; khi nối lại **Then** tự tải lại danh sách (BR-12).
9. **Given** người dùng đổi chi nhánh làm việc hoặc rời màn KDS, **When** đổi chi nhánh/rời trang, **Then** KDS rời kênh bếp của chi nhánh cũ và chỉ nghe kênh của chi nhánh mới (hoặc không nghe nữa).
10. **Given** KDS vẫn để thăm dò định kỳ 30 giây như lưới an toàn, **When** sự kiện tới, **Then** danh sách được tải lại ngay (không chờ tới nhịp thăm dò kế tiếp).

### Trường hợp biên

- Hai màn KDS cùng chi nhánh (vd. hai máy bếp) đều nhận và tải lại danh sách khi có sự kiện.
- Sự kiện tới khi KDS đang tải dở hoặc đang gọi API khác → tải lại bình thường, không làm hỏng trạng thái Hoàn tác đang hiển thị.
- Sự kiện tới cho chi nhánh khác với chi nhánh đang chọn trên KDS → không xảy ra vì mỗi màn chỉ nghe kênh của chi nhánh đang chọn.
- Phát sự kiện lỗi (Reverb/queue tạm lỗi) sau khi thao tác đã lưu thành công → thao tác vẫn thành công (không trả lỗi cho người dùng), lỗi phát được ghi nhận; KDS vẫn cập nhật nhờ thăm dò 30 giây.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI phát sự kiện "lượt gọi đã xác nhận" lên kênh riêng tư `branch.{id}.kitchen` (đúng chi nhánh của lượt gọi) khi nhân viên xác nhận lượt gọi thành công, kèm mã chi nhánh và mã lượt gọi.
- **FR-002**: Hệ thống PHẢI phát cùng sự kiện "lượt gọi đã xác nhận" khi một lượt gọi được tạo mới và chi nhánh bật Tự động xác nhận (không phát lại cho yêu cầu trùng khóa idempotency).
- **FR-003**: Hệ thống PHẢI phát sự kiện "món bị hủy" lên kênh riêng tư `branch.{id}.kitchen` (đúng chi nhánh) khi món bị hủy thành công, dù hủy bởi nhân viên (S-05) hay khách tự hủy (H-08), kèm mã chi nhánh, mã lượt gọi, mã món.
- **FR-004**: Hệ thống PHẢI không phát sự kiện khi thao tác xác nhận/hủy thất bại; lỗi khi phát sự kiện sau khi đã lưu thành công PHẢI không làm thao tác trả lỗi cho người dùng.
- **FR-005**: Màn KDS PHẢI nghe kênh riêng tư `branch.{id}.kitchen` của chi nhánh đang chọn bằng Echo dùng chung (RT-03) với hai sự kiện "lượt gọi đã xác nhận" và "món bị hủy" (tên sự kiện trần, không namespace), và tải lại danh sách món Đang làm mỗi khi nhận sự kiện.
- **FR-006**: Khi đổi chi nhánh hoặc rời màn KDS, màn PHẢI rời kênh bếp của chi nhánh cũ; đổi chi nhánh thì đăng ký kênh bếp của chi nhánh mới.
- **FR-007**: Màn KDS PHẢI hiện banner "Mất kết nối" theo trạng thái kết nối (RT-03) và tự tải lại danh sách khi kết nối lại sau khi mất kết nối (RT-12 / BR-12).
- **FR-008**: PHẢI có kiểm thử tự động: phía backend cho phát sự kiện (xác nhận, tự động xác nhận, hủy nhân viên, hủy khách, thao tác lỗi không phát); phía frontend cho nghe kênh, tải lại khi nhận sự kiện, đổi chi nhánh/rời trang rời kênh.

## Tiêu chí thành công

- **SC-001**: Thẻ món mới hoặc món đã hủy được cập nhật trên KDS trong dưới 2 giây kể từ khi thao tác thành công.
- **SC-002**: 100% sự kiện xác nhận/hủy chỉ tới các màn KDS của đúng chi nhánh liên quan, không tới chi nhánh khác.
- **SC-003**: KDS cập nhật mà không cần tải lại trang và không phụ thuộc vào nhịp thăm dò 30 giây.
- **SC-004**: Hạng mục hoàn thành trong 2 giờ làm việc.

## Giả định

- Sự kiện chỉ mang mã định danh (chi nhánh, lượt gọi, món); KDS tải lại toàn bộ danh sách qua API K-01 hiện có thay vì tự áp dụng thay đổi từng phần — đơn giản, đúng dữ liệu kể cả khi có trạm/phiên thay đổi, và dùng lại cùng hàm tải lại của RT-12.
- Sự kiện phát ngay (`immediately`) để KDS nhận trong dưới 2 giây kể cả khi queue worker chưa chạy; lỗi phát được báo cáo chứ không làm hỏng thao tác đã lưu.
- Kênh `branch.{id}.kitchen` đã được ủy quyền ở RT-01 (Owner/Manager/Kitchen được giao chi nhánh); không thay đổi quy tắc ủy quyền.
- Giữ thăm dò 30 giây hiện có của KDS làm lưới an toàn (đồng thời cập nhật thời gian chờ trên thẻ); sự kiện thời gian thực thay nhịp chờ 30 giây ở luồng chính.
- "Hủy món" gồm cả hai đường hủy hiện có: nhân viên/quản lý hủy (S-05) và khách tự hủy món Chờ xác nhận (H-08).
- Gửi trùng khóa idempotency trả lại lượt gọi cũ không phát lại sự kiện.

## Ngoài phạm vi

- Sự kiện lượt gọi mới → màn nhân viên (`branch.{id}.service`) — thuộc RT-04.
- Sự kiện trạng thái món (Sẵn sàng/Đang làm do KDS khác chuyển), đóng bàn → kênh khách `session.{token}` — thuộc RT-06, RT-07.
- Âm thanh khi có thẻ KDS mới — thuộc RT-09.
- Gỡ kênh thử `spike.private`/`spike.denied` và route spike — làm khi RT-04/RT-05 không còn phụ thuộc test cũ (giữ nguyên để không phá test N-05/RT-01).
- Thay đổi giao diện KDS khác (màu, gộp món, hoàn tác).
