# Đặc tả tính năng: Spike Echo trên Vue nhận sự kiện

**Mã PBI**: N-04
**Hạng mục lộ trình**: N-04
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Đội phát triển cần biết chắc rằng frontend Vue có thể kết nối tới Reverb (đã dựng ở N-03) bằng Laravel Echo và nhận được sự kiện realtime hiển thị trên màn hình, trước khi xây các màn hình nghiệp vụ thật (gọi nhân viên, cập nhật trạng thái món...). Spike này dựng một trang Vue tối giản dùng `createEcho()` đã có sẵn, lắng nghe kênh thử của N-03, hiển thị sự kiện nhận được, và ghi lại cấu hình client cần thiết để các hạng mục realtime sau (N-05, RT-01, RT-02...) dựa vào.

## Kịch bản & luồng người dùng

### Luồng chính

Lập trình viên mở trang spike trên trình duyệt (route riêng, không lẫn vào menu nghiệp vụ), trang tự kết nối Echo tới Reverb và đăng ký kênh thử công khai. Khi phía backend phát một sự kiện thử (theo cách đã làm ở N-03), trang hiển thị ngay nội dung sự kiện nhận được kèm thời điểm nhận.

### Kịch bản chấp nhận

1. **Given** Reverb, queue worker và API đang chạy theo hướng dẫn N-03, **When** lập trình viên mở trang spike Echo trên Vue, **Then** trang kết nối thành công tới Reverb và hiển thị trạng thái "đã kết nối".
2. **Given** trang spike đang mở và đã đăng ký kênh thử, **When** backend phát sự kiện thử (`queued` hoặc `immediate`) như ở N-03, **Then** trang hiển thị nội dung sự kiện trong vòng 2 giây, không cần tải lại trang.
3. **Given** Reverb chưa chạy hoặc không tới được, **When** lập trình viên mở trang spike, **Then** trang hiển thị rõ trạng thái "chưa kết nối"/lỗi, không treo trắng màn hình.
4. **Given** tài liệu cấu hình client đã viết, **When** người khác làm theo đúng từng bước trên máy mới, **Then** đạt được kết quả ở kịch bản 1–2 mà không cần hỏi thêm.

### Trường hợp biên

- Thiếu hoặc sai biến môi trường `VITE_REVERB_*` thì trang phải báo lỗi kết nối rõ ràng, không im lặng.
- Backend phát nhiều sự kiện liên tiếp thì trang hiển thị được danh sách gần nhất, không chỉ sự kiện cuối bị mất dấu các sự kiện trước.
- Rời trang (unmount) phải ngắt kết nối/rời kênh, không để kết nối WebSocket treo lại.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI có một trang Vue (route riêng cho mục đích spike) dùng `createEcho()` sẵn có để kết nối Reverb khi trang được mở.
- **FR-002**: Trang PHẢI đăng ký lắng nghe kênh thử công khai mà N-03 dùng để phát sự kiện, và hiển thị nội dung từng sự kiện nhận được (tên sự kiện, payload, thời điểm nhận).
- **FR-003**: Trang PHẢI hiển thị trạng thái kết nối hiện tại (đang kết nối / đã kết nối / lỗi hoặc mất kết nối).
- **FR-004**: Hệ thống PHẢI ngắt kết nối Echo và rời kênh khi trang bị rời đi (unmount), không để lại kết nối thừa.
- **FR-005**: Hệ thống PHẢI ghi lại cấu hình client (biến môi trường, các bước chạy kèm backend N-03) trong tài liệu dự án để người khác dựng lại được.
- **FR-006**: Kết quả spike PHẢI được ghi vào `docs/yeu-cau-phi-chuc-nang.md` mục 7, kể cả khi có điểm chưa chạy được.

## Tiêu chí thành công

- **SC-001**: Một sự kiện thử phát từ backend (theo cách N-03) hiển thị trên trang Vue trong dưới 2 giây.
- **SC-002**: Người khác đọc tài liệu cấu hình client có thể dựng lại trang spike và thấy sự kiện trong môi trường mới mà không cần hỏi người viết.
- **SC-003**: Trang phân biệt rõ ràng ba trạng thái (đang kết nối / đã kết nối / lỗi) mà không cần đọc console trình duyệt.
- **SC-004**: Spike hoàn thành trong 2 giờ làm việc; nếu vượt thì dừng và ghi kết luận hiện có.

## Thực thể dữ liệu

Không có thực thể dữ liệu mới hay thay đổi migration. Spike chỉ dùng sự kiện và kênh thử đã có từ N-03.

## Giả định

- Dùng lại các route/kênh thử và event đã có từ N-03 (`/api/realtime/spike/*`, kênh công khai), không tạo kênh/sự kiện nghiệp vụ mới.
- Dùng lại `createEcho()` trong `src/lib/echo.ts` và biến môi trường `VITE_REVERB_*` đã có trong `.env.example`, không đổi kiến trúc kết nối.
- Trang spike là route tạm, không lẫn vào luồng nghiệp vụ khách/nhân viên; không cần giao diện đẹp theo prototype, chỉ cần rõ ràng để kiểm chứng.
- Ủy quyền kênh private (`broadcasting/auth`) thuộc N-05, không xử lý trong spike này; trang spike chỉ dùng kênh công khai.
- Môi trường kiểm chứng giống N-03: Reverb, queue worker, API chạy local theo quickstart N-03.

## Ngoài phạm vi

- Ủy quyền kênh private và `POST /broadcasting/auth` (N-05, RT-01, RT-02).
- Các kênh và sự kiện nghiệp vụ thật (`branch.{id}.service`, `session.{token}`...).
- Giao diện hoàn chỉnh theo prototype, xử lý responsive, animation.
- Triển khai production, giám sát kết nối, tự động reconnect nâng cao ngoài cơ chế mặc định của Echo/pusher-js.
