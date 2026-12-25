# Đặc tả tính năng: Nhắc lượt gọi chờ quá 3 phút

**Mã PBI**: RT-10
**Hạng mục lộ trình**: RT-10 (FE, 2 giờ, phụ thuộc RT-09)
**Ngày tạo**: 2026-12-24
**Trạng thái**: Nháp

## Mô tả tổng quan

Màn nhân viên xử lý yêu cầu (`/admin/service-requests`, `ServiceRequestsView.vue`) hiện tô đỏ và kêu lại âm thanh cho các yêu cầu (gọi phục vụ, xin thêm đồ...) đang ở trạng thái "Chờ xử lý" mà đã quá 3 phút kể từ lúc tạo, để nhân viên không bỏ sót yêu cầu chờ lâu.

## Kịch bản & luồng người dùng

### Luồng chính

1. Khách gửi yêu cầu (gọi phục vụ...), yêu cầu hiện trong danh sách với trạng thái "Chờ xử lý".
2. Nhân viên chưa tiếp nhận trong 3 phút → mục đó tự động đổi sang giao diện cảnh báo (viền/nền đỏ) và phát lại âm thanh nhắc (nếu đã bật âm thanh ở RT-09).
3. Nhân viên bấm "Tiếp nhận" hoặc "Xử lý xong" → mục thoát trạng thái cảnh báo ngay (đổi trạng thái khác `pending` hoặc biến mất khỏi danh sách).

### Kịch bản chấp nhận

1. Yêu cầu mới tạo (< 3 phút): hiển thị bình thường, không tô đỏ.
2. Yêu cầu `pending` đã quá 3 phút: tô đỏ, có kêu lại âm thanh đúng một lần cho mỗi yêu cầu vượt ngưỡng (không kêu liên tục mỗi giây).
3. Yêu cầu đã `acknowledged`/`resolved`/`cancelled` dù tạo đã lâu: không tô đỏ (đã có người xử lý).
4. Nhân viên tiếp nhận một yêu cầu đang tô đỏ → hết đỏ ngay sau khi tiếp nhận thành công.
5. Mở màn hình lần đầu đã có sẵn yêu cầu `pending` quá 3 phút (ví dụ do nhân viên vừa đổi ca) → vẫn tô đỏ ngay, không bắt buộc phải kêu lại âm thanh ở lần tải đầu tiên (tránh ồn ào khi vừa mở trang).

### Trường hợp biên

- Không bật âm thanh (RT-09): vẫn tô đỏ bình thường, chỉ không có tiếng.
- Nhiều yêu cầu cùng vượt ngưỡng trong cùng một lần làm mới: chỉ kêu một tiếng cho lần làm mới đó, không kêu dồn theo số lượng.
- Thời điểm biên đúng 3 phút: tính từ thời gian tạo (`created_at`) theo đồng hồ của trình duyệt; sai số vài giây do chu kỳ làm mới (realtime 10 giây hoặc thăm dò) chấp nhận được.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI tô đỏ (đổi màu nền/viền rõ rệt so với trạng thái chờ bình thường) cho mỗi yêu cầu đang ở trạng thái "Chờ xử lý" mà đã quá 3 phút kể từ lúc tạo.
- **FR-002**: Hệ thống PHẢI tự cập nhật trạng thái tô đỏ theo thời gian thực mà không cần nhân viên tải lại trang (kiểm tra định kỳ, không cần đợi có yêu cầu mới).
- **FR-003**: Hệ thống PHẢI phát lại âm thanh nhắc khi phát hiện có yêu cầu vừa vượt ngưỡng 3 phút (nếu nhân viên đã bật âm thanh), tối đa một lần cho mỗi đợt kiểm tra, không lặp lại liên tục cho cùng một yêu cầu.
- **FR-004**: Hệ thống KHÔNG ĐƯỢC tô đỏ hoặc nhắc âm thanh cho yêu cầu đã được tiếp nhận, xử lý xong, hoặc hủy.
- **FR-005**: Khi nhân viên tiếp nhận/xử lý xong một yêu cầu đang tô đỏ, hệ thống PHẢI gỡ trạng thái cảnh báo khỏi yêu cầu đó ngay sau thao tác thành công.

## Tiêu chí thành công

- **SC-001**: Yêu cầu "Chờ xử lý" quá 3 phút luôn được tô đỏ trong vòng tối đa một chu kỳ làm mới (≤ 10 giây) kể từ khi vượt ngưỡng, không cần nhân viên thao tác gì.
- **SC-002**: Không có cảnh báo tô đỏ hoặc âm thanh nào xuất hiện cho yêu cầu chưa quá 3 phút hoặc đã được xử lý.

## Giả định

- Ngưỡng 3 phút là cố định (không cấu hình theo chi nhánh), áp dụng cho mọi loại yêu cầu (gọi phục vụ, xin thêm đồ, khác) — khác với ngưỡng món bếp (K-05) vốn đọc từ cấu hình chi nhánh.
- Tận dụng cơ chế làm mới định kỳ đã có của `ServiceRequestsView.vue` (thăm dò 10 giây + realtime) để tính lại thời gian chờ, không cần thêm bộ đếm riêng ở client.
- Dùng lại `useAlertSound().beep()` (RT-09) để phát âm thanh nhắc, không thêm file âm thanh mới.
- Không đổi hợp đồng API; mọi tính toán "quá 3 phút" thực hiện ở FE dựa trên `created_at` đã có.

## Ngoài phạm vi

- Không nhắc qua kênh khác (thông báo đẩy, email, rung điện thoại).
- Không áp dụng cho màn KDS (`/kds`) — đã có cơ chế cảnh báo riêng theo món (K-05).
- Không cho phép nhân viên tắt/chỉnh ngưỡng 3 phút.
