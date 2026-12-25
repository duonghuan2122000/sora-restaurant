# Đặc tả tính năng: Thông báo món chờ duyệt / kết quả duyệt

**Mã PBI**: P-08
**Hạng mục lộ trình**: P-08
**Ngày tạo**: 2026-12-24
**Trạng thái**: Nháp

## Mô tả tổng quan

Khi Manager gửi món riêng chi nhánh để duyệt (P-02), mọi Owner cần biết ngay có món đang chờ (hiện chỉ thấy khi tự vào màn Món riêng — P-03/P-05). Khi Owner duyệt hoặc từ chối (P-04), Manager đã gửi cần biết kết quả ngay, kể cả lý do từ chối, để sửa và gửi lại sớm. Thông báo đi qua kênh cá nhân `user.{id}` (RT-02) tới đúng người cần biết.

## Kịch bản & luồng người dùng

### Luồng chính

1. Manager gửi duyệt một món riêng (P-02) → mọi Owner đang mở trang quản trị nhận ngay thông báo "Món … đang chờ bạn duyệt."
2. Owner duyệt hoặc từ chối món (P-04) → Manager đã gửi (người `submitted_by` của lần gửi duyệt gần nhất) đang mở trang quản trị nhận ngay kết quả: "Món … đã được duyệt." hoặc "Món … bị từ chối: <lý do>."

### Kịch bản chấp nhận

1. Hai Owner đang mở `/admin` ở hai máy khác nhau, Manager gửi duyệt một món → cả hai đều thấy thông báo, không ai thấy thông báo của chi nhánh/món khác.
2. Manager gửi món, Owner từ chối kèm lý do → đúng Manager đó thấy lý do; Owner khác không nhận thông báo kết quả (không phải người gửi).
3. Người không mở trang quản trị lúc gửi/duyệt không nhận lại thông báo cũ khi mở lại sau (không có hàng đợi thông báo chưa đọc — ngoài phạm vi, xem bên dưới).

### Trường hợp biên

- Phát thông báo lỗi (Reverb tạm gián đoạn) không được làm hỏng thao tác gửi duyệt/duyệt/từ chối đã lưu — chỉ ghi nhận lỗi, không chặn API.
- Món bị xóa hoặc chi nhánh đổi giữa lúc gửi và lúc duyệt không ảnh hưởng tới việc phát thông báo (thông báo chỉ mang tên món tại thời điểm xử lý).

## Yêu cầu chức năng

- **FR-001**: Khi một món riêng chuyển sang trạng thái Chờ duyệt, hệ thống PHẢI gửi thông báo tới từng tài khoản Owner qua kênh cá nhân `user.{id}` của tài khoản đó, kèm tên món và chi nhánh.
- **FR-002**: Khi một món riêng đang Chờ duyệt được quyết định (duyệt hoặc từ chối), hệ thống PHẢI gửi thông báo kết quả tới đúng tài khoản đã gửi duyệt lần gần nhất, kèm tên món, kết quả và lý do (nếu bị từ chối).
- **FR-003**: Người dùng đang mở trang quản trị PHẢI thấy thông báo xuất hiện trong vòng vài giây mà không cần tải lại trang, và tự biến mất sau một khoảng thời gian ngắn hoặc khi tự đóng.
- **FR-004**: Việc phát thông báo không được làm chậm hay làm hỏng thao tác gửi duyệt/duyệt/từ chối nếu phát thất bại.

## Tiêu chí thành công

- **SC-001**: Gửi một món để duyệt thì mọi Owner đang mở trang quản trị thấy thông báo trong vòng 2 giây, không cần làm mới trang.
- **SC-002**: Duyệt hoặc từ chối một món thì đúng người đã gửi (và chỉ người đó) thấy kết quả trong vòng 2 giây; lý do từ chối hiển thị đầy đủ.
- **SC-003**: Lỗi phát thông báo không khiến thao tác gửi duyệt/duyệt/từ chối trả lỗi cho người dùng.

## Giả định

- Thông báo chỉ hiện thời (không lưu lịch sử, không có "đã đọc/chưa đọc"); người không mở trang khi sự kiện xảy ra sẽ không thấy lại — nằm trong phạm vi MVP đã chốt (không có hệ thống thông báo bền vững ở giai đoạn này).
- "Owner" là mọi tài khoản có `role = 'owner'` tại thời điểm gửi duyệt (không giới hạn theo chi nhánh, vì Owner có toàn quyền mọi chi nhánh).
- Người nhận kết quả là `submitted_by` của bản ghi `item_approvals` mới nhất của món đó (người gửi duyệt lần gần nhất), đúng với BR "Manager đề xuất, Owner duyệt" — không thông báo cho người tạo món ban đầu nếu khác người gửi.

## Ngoài phạm vi

- Hàng đợi/trung tâm thông báo chưa đọc, thông báo qua email/push ngoài trình duyệt, đánh dấu đã đọc.
- Thông báo cho các sự kiện duyệt món khác ngoài món riêng chi nhánh (vd. sửa món đã duyệt cần duyệt lại — P-07, chưa làm).
