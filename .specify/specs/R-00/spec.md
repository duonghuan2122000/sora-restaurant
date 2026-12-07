# Đặc tả tính năng: Seeder đơn mẫu nhiều ngày, nhiều chi nhánh

**Mã PBI**: R-00
**Hạng mục lộ trình**: R-00
**Ngày tạo**: 2026-12-07
**Trạng thái**: Nháp

## Mô tả tổng quan

Tạo bộ dữ liệu mẫu (seeder) gồm nhiều ngày, nhiều chi nhánh, nhiều bàn đã đóng với đơn hàng đã phục vụ, để các hạng mục báo cáo (R-01 doanh thu, R-04 top món, R-06 báo cáo hủy món, R-07 thời gian phục vụ) có dữ liệu thật để phát triển và kiểm thử ngay, không phải tự tạo dữ liệu thủ công.

## Kịch bản & luồng người dùng

### Luồng chính
Developer/CI chạy lệnh seed dữ liệu mẫu trên môi trường local hoặc staging → hệ thống sinh ra nhiều chi nhánh (nếu chưa có), nhiều bàn, nhiều phiên bàn (table_sessions) đã đóng trải trên nhiều ngày gần đây, mỗi phiên có một hoặc nhiều đơn (order_batches) với các món (order_items) đã ở trạng thái phục vụ (một số bị hủy để có dữ liệu cho báo cáo hủy món) → dữ liệu sẵn sàng để các API báo cáo tính toán và hiển thị ra số liệu có ý nghĩa (không phải toàn 0 hoặc dữ liệu rời rạc).

### Kịch bản chấp nhận
1. Chạy seeder trên database trống (đã có migration) → không lỗi, kết thúc thành công.
2. Sau khi seed, có ít nhất 2 chi nhánh, mỗi chi nhánh có dữ liệu trải trên nhiều ngày khác nhau (ví dụ 7–14 ngày gần nhất).
3. Mỗi ngày mỗi chi nhánh có nhiều phiên bàn đã `closed`, mỗi phiên có order_batches/order_items với `unit_price_snapshot`, `item_name_snapshot` khớp với giá/tên món tại thời điểm (không bắt buộc khớp giá hiện tại, vì là snapshot).
4. Có tồn tại một số order_items ở trạng thái đã hủy (`cancel_reason` có giá trị) để phục vụ báo cáo hủy món sau này.
5. Có tồn tại các mốc thời gian theo trạng thái món (gọi → xác nhận → sẵn sàng → phục vụ) khác nhau hợp lý (không cùng một thời điểm) để phục vụ báo cáo thời gian phục vụ trung bình sau này.
6. Chạy lại seeder nhiều lần trên cùng môi trường không gây lỗi trùng khóa (idempotent hoặc seeder tự dọn dữ liệu mẫu cũ trước khi tạo lại).
7. Tổng giá trị món đã phục vụ của các bàn đã đóng tính ra được một số dương hợp lý (khác 0) khi tổng hợp thủ công, đúng với định nghĩa "doanh thu" đã chốt.

### Trường hợp biên
- Phiên bàn có đơn nhưng toàn bộ món bị hủy (doanh thu phiên đó = 0) — vẫn phải có ít nhất một phiên như vậy để kiểm thử báo cáo không cộng nhầm món hủy vào doanh thu.
- Có ngày không có đơn nào ở một chi nhánh (để báo cáo theo ngày xử lý được ngày trống).
- Dữ liệu trải qua ranh giới nửa đêm/đổi ngày để kiểm thử nhóm theo ngày đúng theo giờ địa phương.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cung cấp một seeder có thể chạy bằng lệnh artisan chuẩn của framework, tạo dữ liệu mẫu cho ít nhất 2 chi nhánh.
- **FR-002**: Seeder PHẢI tạo dữ liệu trải trên nhiều ngày gần đây (tối thiểu 7 ngày) cho mỗi chi nhánh.
- **FR-003**: Seeder PHẢI tạo các phiên bàn ở trạng thái `closed` kèm order_batches và order_items có snapshot tên/giá, một phần ở trạng thái đã phục vụ và một phần đã hủy.
- **FR-004**: Seeder PHẢI tạo order_items với các mốc thời gian theo trạng thái (gọi, xác nhận, sẵn sàng, phục vụ) khác nhau và theo đúng thứ tự thời gian.
- **FR-005**: Seeder PHẢI chạy lại được nhiều lần mà không lỗi trùng khóa/ràng buộc duy nhất (dọn dữ liệu mẫu cũ của mình trước khi tạo lại, hoặc dùng khóa nhận diện riêng để tránh đụng dữ liệu người dùng thật tạo ra).
- **FR-006**: Seeder PHẢI tái sử dụng các bảng và quy tắc dữ liệu đã có (branches, tables, table_sessions, order_batches, order_items, menu_items) đúng theo mô hình dữ liệu đã chốt, không tạo bảng mới.
- **FR-007**: Dữ liệu sinh ra PHẢI tuân thủ quy tắc tiền là số nguyên VNĐ.

## Tiêu chí thành công

- **SC-001**: Sau khi chạy seeder, truy vấn tổng giá trị món đã phục vụ của các bàn đã đóng theo từng chi nhánh, từng ngày cho ra số liệu khác 0 và hợp lý (có biến động giữa các ngày/chi nhánh).
- **SC-002**: Chạy seeder 2 lần liên tiếp trên cùng một database không phát sinh lỗi và không nhân đôi vô hạn số lượng bản ghi (có đường biên rõ ràng cho dữ liệu mẫu).
- **SC-003**: Dữ liệu mẫu có đủ các trạng thái biên (món hủy, phiên không doanh thu, ngày trống) để các hạng mục báo cáo R-01, R-04, R-06, R-07 có thể viết test dựa trên seeder này mà không cần seed thêm riêng.

## Thực thể chính

Tái sử dụng các thực thể đã có trong mô hình dữ liệu (mục 8, docs/nghiep-vu.md): `branches`, `tables`, `areas`, `menu_items`, `table_sessions`, `order_batches`, `order_items`. Seeder không thêm thực thể/bảng mới.

## Giả định

- Seeder chạy trong môi trường local/dev/staging/test, không chạy seeder dữ liệu mẫu này trên production.
- Số lượng chi nhánh, bàn, ngày, đơn cụ thể do người thực hiện kỹ thuật tự quyết định ở mức hợp lý để vừa đủ dữ liệu kiểm thử mà không làm chậm migrate:fresh (ví dụ 2–3 chi nhánh, 7–14 ngày, vài chục đơn/ngày/chi nhánh) — không có yêu cầu nghiệp vụ nào bắt số lượng chính xác.
- Nếu môi trường chưa có menu/chi nhánh mẫu (từ seeder nền tảng khác), seeder này tự tạo đủ chi nhánh/bàn/món tối thiểu để chạy được độc lập.
- Dữ liệu là giả lập cho mục đích phát triển/kiểm thử, không đại diện số liệu kinh doanh thật.

## Ngoài phạm vi

- Không xây dựng API hoặc màn hình báo cáo nào (thuộc R-01, R-04, R-06, R-07).
- Không tạo dữ liệu cho người dùng (users), duyệt món riêng chi nhánh, hay service_requests.
- Không seed dữ liệu cho production.
