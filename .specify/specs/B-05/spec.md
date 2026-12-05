# Đặc tả tính năng: Xác định chi nhánh đang mở cửa và giờ mở cửa tiếp theo

**Mã PBI**: B-05
**Hạng mục lộ trình**: B-05
**Ngày tạo**: 2026-12-05
**Trạng thái**: Đã duyệt (tự chọn các điểm làm rõ, xem Giả định)

## Mô tả tổng quan

Hệ thống cần trả lời được hai câu hỏi cho một chi nhánh tại một thời điểm bất kỳ: "chi nhánh có đang mở cửa không?" và, nếu đang đóng, "khi nào mở cửa lần tới?". Kết quả dùng để khóa nút gọi món ngoài giờ và hiện giờ mở cửa tiếp theo cho khách (BR-07). Hạng mục chỉ gồm phần tính toán ở backend; API cấu hình giờ/ngày nghỉ là B-06, màn khách là F-13.

## Kịch bản & luồng người dùng

### Luồng chính
- Khách quét QR ngoài giờ → hệ thống xác định chi nhánh đang đóng và cho biết giờ mở cửa tiếp theo để hiện "Mở lúc 8:00 thứ Ba".
- Khách quét QR trong giờ → chi nhánh được xác định là đang mở, cho phép gọi món.

### Kịch bản chấp nhận
1. Chi nhánh mở 08:00–22:00 thứ Hai; 10:00 thứ Hai (giờ Việt Nam) → đang mở.
2. Cùng chi nhánh, 07:59 → đóng, giờ mở tiếp theo là 08:00 cùng ngày; đúng 22:00 → đóng (giờ kết thúc không thuộc khoảng mở).
3. Thời điểm cung cấp theo giờ quốc tế (UTC) vẫn quy đổi đúng sang giờ Việt Nam: 01:00 UTC = 08:00 giờ Việt Nam.
4. Ca qua nửa đêm (mở 18:00–02:00): 23:00 đang mở; 01:00 sáng hôm sau vẫn mở theo ca của ngày trước; 02:00 đóng.
5. Nhiều ca trong ngày (08:00–14:00 và 17:00–22:00): giữa hai ca đóng, giờ mở tiếp theo là 17:00.
6. Thứ không có giờ mở (ví dụ nghỉ Chủ nhật): đóng cả ngày, giờ mở tiếp theo là ngày kế tiếp có ca.
7. Ngày nghỉ đặc biệt (ví dụ Tết): đóng cả ngày dù thứ đó có giờ mở; giờ mở tiếp theo bỏ qua ngày nghỉ.
8. Ca qua nửa đêm bắt đầu từ ngày không nghỉ, sáng hôm sau là ngày nghỉ: phần sau nửa đêm vẫn tính là mở (ca thuộc ngày bắt đầu).
9. Chi nhánh chưa cấu hình giờ mở cửa → coi là mở cả ngày, trừ ngày nghỉ.
10. Chi nhánh tạm đóng hoặc đã đóng hẳn → không mở, không có giờ mở tiếp theo.
11. Không có giờ mở nào trong 14 ngày tới → không có giờ mở tiếp theo (trống).

### Trường hợp biên
- Dữ liệu giờ hoặc ngày nghỉ sai định dạng → bỏ qua phần lỗi, không gây lỗi hệ thống.
- Ca có giờ bắt đầu bằng giờ kết thúc → bỏ qua.
- Ranh giới nửa đêm và chuyển ngày xử lý đúng theo giờ Việt Nam.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI xác định chi nhánh đang mở hay đóng tại một thời điểm cho trước, tính theo giờ Việt Nam (UTC+7) bất kể múi giờ của thời điểm đầu vào.
- **FR-002**: Khoảng mở cửa PHẢI gồm giờ bắt đầu và không gồm giờ kết thúc.
- **FR-003**: PHẢI hỗ trợ nhiều ca mỗi ngày và ca qua nửa đêm; phần sau nửa đêm thuộc ca của ngày bắt đầu.
- **FR-004**: Ngày nghỉ PHẢI khiến chi nhánh đóng cả ngày dương lịch đó (giờ Việt Nam).
- **FR-005**: Khi đang đóng, PHẢI trả giờ mở tiếp theo (ngày + giờ), bỏ qua ngày nghỉ và ngày không có ca, tìm trong 14 ngày tới; không có thì trả trống.
- **FR-006**: Chi nhánh có trạng thái khác "hoạt động" PHẢI được coi là đóng, không có giờ mở tiếp theo.
- **FR-007**: Chi nhánh chưa cấu hình giờ PHẢI được coi là mở cả ngày (trừ ngày nghỉ).
- **FR-008**: Dữ liệu cấu hình hỏng PHẢI được xử lý an toàn.
- **FR-009**: PHẢI quy định một định dạng lưu giờ mở cửa và ngày nghỉ dùng chung cho cấu hình (B-06) và màn khách (F-13).

## Tiêu chí thành công

- **SC-001**: Mọi kịch bản chấp nhận 1–11 có test tự động qua 100%.
- **SC-002**: Kết quả luôn đúng theo giờ Việt Nam, kể cả sát nửa đêm, không lệch ngày.
- **SC-003**: Với dữ liệu hỏng, 0 trường hợp báo lỗi hệ thống trong bộ test.
- **SC-004**: Khách ngoài giờ luôn nhận giờ mở tiếp theo cụ thể khi chi nhánh có ca trong 14 ngày tới.

## Thực thể chính

- **Chi nhánh**: giờ mở cửa theo thứ trong tuần, danh sách ngày nghỉ, trạng thái.
- **Ca mở cửa**: cặp giờ bắt đầu – kết thúc trong một thứ.
- **Ngày nghỉ**: ngày dương lịch cụ thể.

## Giả định

- Múi giờ cố định Việt Nam (UTC+7, không đổi giờ mùa hè).
- Ngày nghỉ chỉ là ngày cụ thể (không lặp hằng năm, không khoảng ngày).
- Chưa cấu hình giờ = mở cả ngày; thứ không có ca = nghỉ cả ngày (đã chọn phương án ít chặn kinh doanh).
- Giới hạn tìm giờ mở tiếp theo là 14 ngày.
- Ngày nghỉ tính theo ngày bắt đầu ca.
- `ordering_enabled` là khái niệm riêng, không thuộc hàm này.

## Ngoài phạm vi

- API/form cấu hình giờ và ngày nghỉ (B-06), màn khách (F-13), khung giờ bán của món (BR-08), kiểm tra phiên khi tạm đóng (BR-16).
