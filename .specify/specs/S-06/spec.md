# Đặc tả tính năng: UI hủy món + chọn lý do

**Mã PBI**: S-06
**Hạng mục lộ trình**: S-06
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Nhân viên phục vụ hủy được món còn **Chờ xác nhận** ngay trên màn "Đơn chờ xác nhận" mà không cần nhập lý do; Manager/Owner hủy được món **Đang làm** trên màn bếp (KDS) và bắt buộc chọn/nhập lý do theo BR-09. Giao diện gợi ý sẵn các lý do thường gặp ("Khách đổi ý", "Làm sai", "Hết nguyên liệu") nhưng vẫn cho nhập lý do tự do tối đa 500 ký tự. Mọi thao tác hủy dùng API hủy món của S-05 (người hủy, lý do, nhật ký do server ghi).

## Kịch bản & luồng người dùng

### Luồng chính

1. Nhân viên mở `/admin/orders` ("Đơn chờ xác nhận"), thấy từng món trong lượt gọi có nút **Hủy món**.
2. Bấm **Hủy món** → hộp thoại hỏi lý do (không bắt buộc): chọn nhanh một gợi ý hoặc nhập lý do khác, hoặc để trống → bấm **Xác nhận hủy**.
3. Món biến mất khỏi lượt gọi; nếu lượt gọi không còn món nào thì lượt đó cũng không còn hiện trong danh sách chờ xác nhận.
4. Với món **Đang làm**, Manager/Owner mở màn bếp (KDS), thấy nút **Hủy món** trên từng món. Hộp thoại bắt buộc chọn/nhập lý do; để trống sẽ bị chặn kèm thông báo. Xác nhận xong món biến mất khỏi thẻ bếp.
5. Nhân viên phục vụ và Bếp/Bar không thấy nút **Hủy món** trên KDS (món Đang làm chỉ Manager/Owner được hủy).

### Kịch bản chấp nhận

1. **Given** món đang Chờ xác nhận trên `/admin/orders` **When** nhân viên bấm Hủy món, để trống lý do và xác nhận **Then** món biến mất khỏi danh sách, không gửi lý do tới server.
2. **Given** món đang Chờ xác nhận **When** nhân viên chọn gợi ý "Hết nguyên liệu" và xác nhận **Then** hệ thống gửi lý do "Hết nguyên liệu" và món biến mất.
3. **Given** món đang Chờ xác nhận **When** nhân viên nhập lý do tự do rồi xác nhận **Then** lý do được gửi đi (bỏ khoảng trắng đầu/cuối).
4. **Given** món đang Đang làm **When** Manager/Owner mở hộp thoại hủy và xác nhận mà không nhập lý do **Then** giao diện chặn, báo lỗi yêu cầu lý do, không gọi API.
5. **Given** món đang Đang làm **When** Manager/Owner chọn/nhập lý do và xác nhận **Then** hệ thống gửi lý do và món biến mất khỏi màn bếp.
6. **Given** màn bếp đang mở **When** người dùng có vai trò Kitchen hoặc Staff **Then** không có nút Hủy món nào.
7. **Given** hộp thoại hủy món **When** người dùng bấm **Thôi** (hoặc Esc) **Then** hộp thoại đóng, không gọi API, món giữ nguyên.
8. **Given** API từ chối vì món vừa được xử lý/phiên đã đóng (xung đột trạng thái) **When** người dùng xác nhận hủy **Then** hiện thông báo lỗi và danh sách được tải lại theo trạng thái thật.
9. **Given** API từ chối vì không đủ quyền hoặc lý do không hợp lệ **When** người dùng xác nhận hủy **Then** hộp thoại vẫn mở và hiện thông báo lỗi từ server.
10. **Given** hộp thoại hủy món **When** người dùng nhập lý do dài hơn 500 ký tự **Then** giao diện chặn (không cho nhập quá 500/hoặc báo lỗi) và không gửi lý do dài hơn 500.

### Trường hợp biên

- Lượt gọi chỉ có một món Chờ xác nhận, hủy món đó: lượt gọi rỗng không hiện trong danh sách chờ xác nhận (server vẫn giữ lượt rỗng theo S-05).
- Hai người cùng hủy một món: người sau nhận xung đột trạng thái, thấy thông báo và danh sách tải lại.
- Mất mạng khi xác nhận hủy: hiện thông báo lỗi, món giữ nguyên trong hộp thoại để thử lại.
- Chế độ "Gộp món" trên màn bếp: không hiện nút Hủy món ở danh sách gộp; hủy theo từng món ở chế độ thẻ.
- Nhập toàn khoảng trắng cho món Đang làm: coi như để trống, bị chặn.

## Yêu cầu chức năng

- **FR-001**: Màn "Đơn chờ xác nhận" PHẢI có thao tác **Hủy món** cho mỗi món Chờ xác nhận, dùng được với Owner/Manager/Staff.
- **FR-002**: Hộp thoại hủy món PHẢI có các gợi ý lý do "Khách đổi ý", "Làm sai", "Hết nguyên liệu", ô nhập lý do tự do tối đa 500 ký tự, nút xác nhận và nút đóng.
- **FR-003**: Với món Chờ xác nhận, lý do là tùy chọn (để trống thì không gửi lý do).
- **FR-004**: Với món Đang làm, nút Hủy món PHẢI chỉ hiện cho Owner/Manager; lý do bắt buộc và giao diện PHẢI chặn xác nhận khi lý do rỗng/toàn khoảng trắng hoặc quá 500 ký tự.
- **FR-005**: Khi hủy thành công, món PHẢI biến mất khỏi danh sách đang xem; lượt gọi chờ xác nhận không còn món nào thì không hiện nữa.
- **FR-006**: Khi API từ chối do xung đột trạng thái (món đã hủy/đã xác nhận/phiên đã đóng), giao diện PHẢI hiện thông báo và tải lại danh sách.
- **FR-007**: Khi API từ chối vì lý do không đủ quyền/lỗi dữ liệu, giao diện PHẢI hiện thông báo lỗi và giữ nguyên dữ liệu.
- **FR-008**: Trong lúc đang gửi yêu cầu hủy, giao diện PHẢI chặn bấm lặp và hiển thị trạng thái đang xử lý.

## Tiêu chí thành công

- **SC-001**: Nhân viên hủy món Chờ xác nhận trong tối đa 3 thao tác (Hủy món → Xác nhận hủy, không cần nhập lý do).
- **SC-002**: 100% thao tác hủy món Đang làm khi thiếu lý do bị chặn ở giao diện.
- **SC-003**: 100% lần hủy thành công gửi đúng lý do người dùng đã chọn/nhập (đã bỏ khoảng trắng đầu/cuối) tới API S-05.
- **SC-004**: Không có nút hủy món Đang làm cho vai trò Kitchen/Staff.

## Thực thể chính

- **Món trong đơn (order_items)**: món Chờ xác nhận/Đang làm được chọn hủy; sau khi hủy biến mất khỏi danh sách đang xử lý.
- **Lý do hủy**: văn bản tự do tối đa 500 ký tự, có gợi ý sẵn theo BR-09.

## Giả định

- Gợi ý lý do đúng theo BR-09: "Khách đổi ý", "Làm sai", "Hết nguyên liệu"; người dùng vẫn nhập lý do khác hoặc kết hợp tự do.
- Màn KDS dùng chung cho Manager/Owner (xem theo trạm) và Kitchen; chỉ Manager/Owner thấy nút Hủy món.
- Lượt gọi rỗng sau khi hủy hết món bị ẩn khỏi danh sách chờ xác nhận ở giao diện; server không tự xóa lượt (S-05).
- Không có bước xác nhận hai lần cho hủy món Chờ xác nhận (mở hộp thoại → xác nhận là đủ).
- Không đổi nghiệp vụ nên không sửa `docs/`.

## Ngoài phạm vi

- API hủy món (S-05) và ghi nhật ký/báo cáo hủy món (R-06).
- Hủy cả lượt gọi hoặc hủy hàng loạt nhiều món cùng lúc.
- Hoàn tác món đã hủy.
- Thông báo thời gian thực (RT-04, RT-06) và khách tự hủy (H-08).
- Giao diện chi tiết phiên bàn riêng (danh sách mọi món của phiên) — chưa có API/hạng mục trong lộ trình.
