# Đặc tả tính năng: API đổi QR (thu hồi token)

**Mã PBI**: D-06
**Hạng mục lộ trình**: D-06
**Ngày tạo**: 2026-12-06
**Trạng thái**: Nháp

## Mô tả tổng quan

Khi QR của một bàn bị lạm dụng (ví dụ khách chụp mang về nhà rồi gọi món bậy), nhân viên quản lý chi nhánh cần đổi sang mã QR mới cho bàn đó. Token cũ phải mất hiệu lực ngay lập tức, và việc đổi QR phải được ghi lại trong nhật ký hệ thống để tra soát sau này.

## Kịch bản & luồng người dùng

### Luồng chính

Given một bàn đang hoạt động với `qr_token` hiện tại,
When Manager (của chi nhánh đó) hoặc Owner gọi API đổi QR cho bàn,
Then hệ thống sinh `qr_token` mới ngẫu nhiên, duy nhất, thay cho token cũ; token cũ không còn dùng được để vào menu/gọi món của bàn này; hành động được ghi vào nhật ký (ai, chi nhánh, bàn, thời điểm); phản hồi trả về token mới để nhân viên in lại QR.

### Kịch bản chấp nhận

1. Manager thuộc chi nhánh của bàn gọi API đổi QR cho bàn đang `active` → trả về token mới (khác token cũ), bàn vẫn giữ các thuộc tính khác (tên, khu vực, trạng thái bật/tắt); dùng token cũ truy cập menu trả lỗi "không còn hiệu lực" như QR bị tắt/không hợp lệ.
2. Owner đổi QR cho bàn ở bất kỳ chi nhánh nào → thành công tương tự.
3. Manager của chi nhánh khác (không được giao bàn đó) gọi API đổi QR → bị từ chối (không có quyền).
4. Đổi QR cho bàn không tồn tại → trả lỗi không tìm thấy.
5. Sau khi đổi QR, nhật ký ghi nhận đúng người thực hiện, chi nhánh, bàn, thời điểm (không cần lưu giá trị token cũ/mới vào nhật ký vì đây là dữ liệu nhạy cảm dùng để truy cập menu).

### Trường hợp biên

- Bàn đang có phiên (`table_session`) mở khi đổi QR: phiên hiện tại không bị ảnh hưởng (khách đang gọi món tiếp tục bình thường qua phiên); chỉ lượt quét QR **tiếp theo** dùng token mới. (Giả định — xem mục Giả định.)
- Đổi QR nhiều lần liên tiếp cho cùng một bàn: mỗi lần đều sinh token mới và ghi nhật ký riêng, không giới hạn số lần.
- Token mới sinh ra trùng với token đang tồn tại của bàn khác: hệ thống phải đảm bảo tính duy nhất trước khi lưu (thử sinh lại nếu trùng).

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho phép Owner, hoặc Manager được giao chi nhánh của bàn, yêu cầu đổi QR (thu hồi token) cho một bàn cụ thể.
- **FR-002**: Hệ thống PHẢI sinh token mới ngẫu nhiên (độ dài và độ khó đoán tương đương token khởi tạo ban đầu của bàn — tối thiểu 12 ký tự) và duy nhất trong toàn hệ thống.
- **FR-003**: Hệ thống PHẢI làm token cũ của bàn mất hiệu lực ngay khi đổi QR thành công — không còn dùng được để truy cập menu/gọi món của bàn đó.
- **FR-004**: Hệ thống PHẢI từ chối yêu cầu đổi QR từ người không có quyền trên chi nhánh của bàn (staff, kitchen, Manager chi nhánh khác).
- **FR-005**: Hệ thống PHẢI trả lỗi rõ ràng khi bàn không tồn tại hoặc không thuộc chi nhánh hợp lệ.
- **FR-006**: Hệ thống PHẢI ghi nhật ký cho mỗi lần đổi QR, gồm người thực hiện, chi nhánh, bàn bị đổi, và thời điểm.
- **FR-007**: Hệ thống PHẢI trả về thông tin bàn kèm token mới trong phản hồi để nhân viên có thể in lại QR.

## Tiêu chí thành công

- **SC-001**: Ngay sau khi đổi QR, 100% yêu cầu dùng token cũ của bàn đó để vào menu đều bị từ chối.
- **SC-002**: 100% lần đổi QR thành công đều có một dòng nhật ký tương ứng, tra được đúng người thực hiện và bàn.
- **SC-003**: Người không có quyền trên chi nhánh không thể đổi QR của bàn thuộc chi nhánh đó trong mọi trường hợp thử.

## Thực thể chính

- **Bàn (table)**: thuộc một chi nhánh, có `qr_token` duy nhất dùng để tạo URL QR; đổi QR = sinh `qr_token` mới thay cho token hiện tại.
- **Nhật ký (audit log)**: bản ghi hành động đổi QR — ai, chi nhánh, bàn, thời điểm.

## Giả định

- "Đổi QR" chỉ sinh token mới cho đúng 1 bàn được chỉ định trong mỗi lần gọi API (không đổi hàng loạt trong phạm vi hạng mục này).
- Phiên bàn (`table_session`) đang mở tại thời điểm đổi QR không bị đóng hay ảnh hưởng; chỉ việc quét QR mới cần dùng token mới, các hoạt động gọi món của phiên đang mở (qua giao diện khách đang có sẵn) không bị chặn ngay lập tức. Đây là hành vi mặc định hợp lý nhất để không làm gián đoạn khách đang dùng bàn; nếu cần chặn ngay cả phiên đang mở, cần hạng mục riêng.
- Không cần giới hạn số lần đổi QR của một bàn.
- Giá trị token (cũ/mới) không bắt buộc phải lưu trong nội dung nhật ký vì mục đích truy soát chỉ cần biết ai/khi nào/bàn nào; tránh lưu thêm dữ liệu nhạy cảm không cần thiết.

## Ngoài phạm vi

- Tải QR PNG/SVG hoặc in standee sau khi đổi (thuộc D-07).
- Giao diện màn hình bàn để bấm nút đổi QR (thuộc D-05/D-07, phần FE).
- Đổi QR hàng loạt cho nhiều bàn cùng lúc.
