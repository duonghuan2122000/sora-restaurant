# Đặc tả tính năng: MySQL cho test

**Mã PBI**: N-06
**Hạng mục lộ trình**: N-06
**Ngày tạo**: 2026-12-05
**Trạng thái**: Hoàn thành

## Mô tả tổng quan
Lập trình viên chạy bộ test backend trên một cơ sở dữ liệu MySQL sạch, tách biệt từng test, không ảnh hưởng dữ liệu phát triển; có hướng dẫn cấu hình rõ ràng.

## Kịch bản
- Lập trình viên làm theo hướng dẫn, tạo DB test và chạy test thành công trên máy mới.
- Mỗi test chạy trên bản sao DB riêng, thay đổi tự hủy khi test xong.
- CI chạy test với MySQL.

## Yêu cầu chức năng
- **FR-001**: Test PHẢI chạy trên MySQL, mỗi test một DB sạch.
- **FR-002**: Có smoke test chứng minh kết nối DB test.
- **FR-003**: Hướng dẫn cấu hình có trong CLAUDE.md của backend.

## Tiêu chí thành công
- **SC-001**: Chạy bộ test từ đầu trên DB trống đều qua.
- **SC-002**: Người mới cấu hình xong test dưới 10 phút theo hướng dẫn.

## Giả định
- Dùng MySQL 8 (CI) hoặc MariaDB tương thích; chưa có migration nên chưa có bảng.

## Ngoài phạm vi
- Migration thật (N-08 trở đi), CI (N-19).
