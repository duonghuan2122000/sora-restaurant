# Đặc tả tính năng: Spike ủy quyền kênh riêng tư

**Mã PBI**: N-05
**Hạng mục lộ trình**: N-05
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Các màn hình nhân viên và bếp sẽ nghe sự kiện realtime trên kênh riêng tư của chi nhánh. Trước khi xây phần ủy quyền thật (RT-01), đội cần chứng minh rằng người đã đăng nhập (theo cách xác thực đã chốt ở N-01: cookie phiên + CSRF) nghe được một kênh riêng tư từ trang Vue, còn người chưa đăng nhập bị từ chối. Spike dùng kênh riêng tư thử, không gắn nghiệp vụ, và ghi lại kết quả cùng cấu hình client.

## Kịch bản & luồng người dùng

### Luồng chính

Lập trình viên đăng nhập trên trang Vue, mở trang spike kênh riêng tư; trang xin quyền nghe kênh riêng tư thử, được chấp nhận và hiển thị sự kiện thử do backend phát. Khi chưa đăng nhập, cùng trang đó xin quyền và bị từ chối, hiển thị rõ, không nhận sự kiện nào.

### Kịch bản chấp nhận

1. **Given** Reverb, queue worker, API chạy và người dùng đã đăng nhập, **When** trang spike đăng ký kênh riêng tư thử, **Then** trang báo "được phép" và nhận sự kiện thử phát từ backend trong dưới 2 giây.
2. **Given** người dùng chưa đăng nhập, **When** trang spike đăng ký cùng kênh, **Then** yêu cầu bị từ chối, trang hiển thị "bị từ chối", và không nhận sự kiện nào dù backend có phát.
3. **Given** người dùng vừa đăng xuất, **When** đăng ký lại kênh, **Then** bị từ chối như kịch bản 2.
4. **Given** người dùng đã đăng nhập, **When** đăng ký kênh thử có quy tắc luôn từ chối, **Then** bị từ chối.
5. **Given** tài liệu cấu hình, **When** người khác làm theo, **Then** tái hiện được kịch bản 1–2.

### Trường hợp biên

- Thiếu mã chống giả mạo (CSRF) trong yêu cầu ủy quyền thì bị từ chối rõ ràng, không im lặng.
- Phiên hết hạn giữa chừng thì lần đăng ký kế tiếp bị từ chối.
- Rời trang thì rời kênh và ngắt kết nối.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI có một kênh riêng tư thử mà chỉ người đã đăng nhập mới được nghe.
- **FR-002**: Hệ thống PHẢI từ chối ủy quyền kênh riêng tư cho người chưa đăng nhập (kể cả đã đăng xuất hoặc phiên hết hạn).
- **FR-003**: Hệ thống PHẢI có kênh riêng tư thử thứ hai luôn từ chối, để chứng minh quy tắc theo từng kênh được áp dụng.
- **FR-004**: Trang Vue spike PHẢI hiển thị trạng thái kênh (đang xin quyền / được phép / bị từ chối) và danh sách sự kiện nhận được.
- **FR-005**: Backend PHẢI phát được một sự kiện thử lên kênh riêng tư để kiểm chứng.
- **FR-006**: Hệ thống PHẢI có bằng chứng kiểm thử tự động cho cả hai kết quả (được phép, bị từ chối).
- **FR-007**: Kết quả và cấu hình client PHẢI được ghi vào `docs/yeu-cau-phi-chuc-nang.md` mục 7, kể cả điểm chưa chạy được.

## Tiêu chí thành công

- **SC-001**: Người đã đăng nhập nhận sự kiện trên kênh riêng tư trong dưới 2 giây kể từ lúc phát.
- **SC-002**: 100% yêu cầu ủy quyền từ người chưa đăng nhập bị từ chối và không nhận được sự kiện.
- **SC-003**: Người khác dựng lại được cả hai kết quả bằng tài liệu mà không cần hỏi người viết.
- **SC-004**: Spike hoàn thành trong 2 giờ làm việc; nếu vượt thì dừng và ghi kết luận hiện có.

## Thực thể chính

Không có thực thể dữ liệu mới và không có migration; dùng lại dữ liệu người dùng/phiên đã có ở N-01.

## Giả định

- Cách xác thực đã chốt ở N-01 là cookie phiên + CSRF, frontend và API cùng site.
- Dùng lại hạ tầng Reverb, queue và trang Echo của N-03/N-04.
- Kênh thử là tạm thời, không phải kênh nghiệp vụ.
- Người dùng thử có sẵn từ N-01.

## Ngoài phạm vi

- Quy tắc theo chi nhánh/vai trò thật (`branch.{id}.service`, `branch.{id}.kitchen`) — thuộc RT-01.
- Composable Echo dùng chung, tự nối lại — thuộc RT-03.
- Bảng người dùng, vai trò thật — thuộc nhóm A/N-09.
