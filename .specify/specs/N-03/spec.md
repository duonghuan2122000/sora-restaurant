# Đặc tả tính năng: Spike Reverb tự host và queue worker

**Mã PBI**: N-03
**Hạng mục lộ trình**: N-03
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Đội phát triển cần biết chắc rằng sự kiện do backend phát ra (đơn mới, gọi nhân viên, đổi trạng thái món) có thể đi tới trình duyệt qua Reverb do chính dự án tự vận hành, và cần chốt cách chạy hàng đợi (queue) cho việc phát sự kiện. Spike này kiểm chứng đường đi đầu-cuối từ API tới Reverb và ghi lại cách chạy để các hạng mục realtime sau (N-04, N-05, RT-01…) dựa vào.

## Kịch bản & luồng người dùng

### Luồng chính

Người vận hành (lập trình viên) dựng môi trường local theo tài liệu, khởi động API, queue worker và Reverb, rồi kích hoạt một thao tác làm phát sự kiện. Sự kiện đi qua queue, tới Reverb, và một client WebSocket nhận được sự kiện đó.

### Kịch bản chấp nhận

1. **Given** Reverb đang chạy và queue worker đang chạy, **When** API phát một sự kiện thử lên một kênh, **Then** một client WebSocket đăng ký kênh đó nhận được sự kiện trong vòng 2 giây.
2. **Given** queue worker đã tắt, **When** API phát một sự kiện thử không dùng `immediately`, **Then** sự kiện nằm chờ trong hàng đợi và chỉ được gửi khi worker chạy lại (không mất).
3. **Given** một sự kiện cần đẩy ngay (ví dụ đơn mới), **When** API phát sự kiện với tùy chọn `immediately`, **Then** sự kiện tới Reverb mà không phụ thuộc vào worker.
4. **Given** tài liệu cách chạy đã viết, **When** người mới làm đúng từng bước, **Then** đạt được kết quả ở kịch bản 1 mà không cần hỏi thêm.

### Trường hợp biên

- Reverb chưa cấu hình `REVERB_APP_SECRET` thì app không khởi động: cần ghi rõ trong tài liệu.
- Khi Reverb mất kết nối rồi nối lại, sự kiện phát sau đó vẫn tới được client đã nối lại.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI phát được một sự kiện thử từ API tới Reverb và client WebSocket nhận được sự kiện đó.
- **FR-002**: Hệ thống PHẢI chốt và ghi lại một driver queue cho broadcasting (bảng cơ sở dữ liệu hoặc Redis), kèm lý do chọn.
- **FR-003**: Hệ thống PHẢI cho phép chạy Reverb như một tiến trình riêng, tách khỏi API, theo cách có thể đặt sau reverse proxy có TLS.
- **FR-004**: Hệ thống PHẢI ghi lại cách chạy (lệnh, biến môi trường, thứ tự khởi động) trong tài liệu dự án.
- **FR-005**: Kết quả spike PHẢI được ghi vào `docs/yeu-cau-phi-chuc-nang.md` mục 7, kể cả khi có điểm chưa chạy được.

## Tiêu chí thành công

- **SC-001**: Một sự kiện thử đi từ API tới client WebSocket trong dưới 2 giây trên máy phát triển.
- **SC-002**: Người khác đọc tài liệu có thể dựng lại đường đi đó trong môi trường mới mà không cần hỏi người viết.
- **SC-003**: Có kết luận rõ về driver queue và về cách tự host Reverb, không để trạng thái "còn cân nhắc" trong mục 7.
- **SC-004**: Spike hoàn thành trong 3 giờ làm việc; nếu vượt thì dừng và ghi kết luận hiện có.

## Thực thể chính

Không có thực thể dữ liệu mới. Spike dùng sự kiện thử và kênh thử, không tạo bảng nghiệp vụ.

## Giả định

- Phạm vi chỉ backend (BE). Client Echo trên Vue thuộc N-04, ủy quyền kênh private thuộc N-05 và RT-01/RT-02.
- Môi trường phát triển dùng MySQL theo N-06 và cấu hình sẵn trong `app/be/.env.example`.
- Driver queue mặc định hiện tại là `database` theo `.env.example`; spike xác nhận hoặc đổi sang Redis dựa trên kết quả thử.
- Kiểm thử tự động được ưu tiên, nhưng spike chấp nhận kiểm chứng thủ công kèm ghi bằng chứng nếu kiểm thử tự động tốn thời gian.

## Ngoài phạm vi

- Ủy quyền kênh private và `POST /broadcasting/auth` (N-05, RT-01, RT-02).
- Client Echo trên frontend (N-04).
- Triển khai production, Reverb trên Laravel Cloud, giám sát và tự động khởi động lại.
- Các kênh nghiệp vụ thật (`branch.{id}.service`, `session.{token}`…).
