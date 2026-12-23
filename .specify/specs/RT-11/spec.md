# Đặc tả tính năng: Sự kiện gọi nhân viên + món sẵn sàng

**Mã PBI**: RT-11
**Hạng mục lộ trình**: RT-11
**Ngày tạo**: 2026-12-22
**Trạng thái**: Đã thi công

## Mô tả tổng quan

Nhân viên biết ngay khi khách gọi và khi bếp làm xong món, không phải tải lại màn hình (nghiep-vu mục 6, bảng thông báo).

## Kịch bản chấp nhận

1. Khách gọi nhân viên → màn "Yêu cầu" của đúng chi nhánh hiện yêu cầu mới, kêu âm thanh (nếu đã bật); bàn trên sơ đồ nhấp nháy.
2. Bếp bấm Sẵn sàng (hoặc Hoàn tác) → màn "Chờ bưng" cập nhật.
3. Mất kết nối rồi nối lại → các màn trên tải lại danh sách (BR-12).

## Yêu cầu chức năng

- **FR-001**: Yêu cầu gọi nhân viên tạo thành công PHẢI báo cho nhân viên đúng chi nhánh; yêu cầu bị từ chối thì không.
- **FR-002**: Chuyển Sẵn sàng và hoàn tác PHẢI làm danh sách chờ bưng cập nhật.
- **FR-003**: Lỗi phát sự kiện KHÔNG được làm hỏng thao tác đã lưu.

## Tiêu chí thành công

- **SC-001**: Màn nhân viên cập nhật trong vòng 2 giây.

## Giả định

- Âm thanh chỉ cho gọi nhân viên (bảng thông báo ghi âm thanh cho mục này; món sẵn sàng chỉ ghi "danh sách Chờ bưng").
- Thăm dò 10 giây của màn Yêu cầu và Sơ đồ bàn được giữ: chưa có sự kiện cho việc thiết bị khác tiếp nhận / xử lý hay các thay đổi bàn khác.

## Ngoài phạm vi

- Sự kiện khi đã bưng, hủy món, đóng bàn, tiếp nhận / xử lý yêu cầu; thông báo toàn cục khi đang ở màn khác.
