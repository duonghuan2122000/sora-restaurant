# Nghiên cứu N-03

## Driver queue cho broadcasting
- **Quyết định**: chốt `QUEUE_CONNECTION=database` cho MVP và môi trường phát triển; sự kiện cần đẩy ngay dùng `immediately`.
- **Lý do**: đã là giá trị trong `app/be/.env.example`; dùng MySQL sẵn có (N-06), không thêm Redis để vận hành; quy mô một chuỗi quán (vài chi nhánh) không cần throughput cao.
- **Phương án khác đã xem xét**: Redis (`redis-server` có sẵn trong sandbox) — nhanh hơn, tốt cho lưu lượng lớn, nhưng thêm một dịch vụ phải chạy và giám sát. Giữ làm phương án nâng cấp nếu spike cho thấy `database` làm chậm giao sự kiện quá 2 giây (SC-001).
- **Cần kiểm chứng khi implement**: độ trễ từ lúc phát đến lúc client nhận khi worker chạy liên tục với driver `database`.

## Chạy Reverb tự host
- **Quyết định**: Reverb chạy như tiến trình riêng bằng `laravel reverb:start` (host/port cấu hình qua `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME`); production đặt sau reverse proxy có TLS, khớp mục 1.4 của `docs/yeu-cau-phi-chuc-nang.md`.
- **Lý do**: tài liệu yêu cầu tự host ổn định; tách tiến trình để restart độc lập với API.
- **Phương án khác đã xem xét**: Reverb trên Laravel Cloud — nằm ngoài phạm vi spike và đã được ghi là hướng production riêng (mục 7).
- **Cần kiểm chứng khi implement**: lệnh thực tế của laravel-rust 0.1.6 cho Reverb (tên lệnh, cờ host/port) — nếu khác `laravel reverb:start`, ghi lệnh đúng vào tài liệu.

## Đường đi sự kiện thử
- **Quyết định**: phát một sự kiện thử từ một route/lệnh tạm trong `app/be`, lên một kênh thử (không phải kênh nghiệp vụ), client kiểm thử là một script WebSocket.
- **Lý do**: kiểm chứng đúng FR-001 mà không đụng kênh nghiệp vụ (thuộc N-05 và RT-01/02).
- **Phương án khác**: nối frontend Echo — thuộc N-04, nằm ngoài phạm vi.
