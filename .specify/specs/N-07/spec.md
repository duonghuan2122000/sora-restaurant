# Đặc tả tính năng: Tách route API theo làn

**Mã PBI**: N-07
**Hạng mục lộ trình**: N-07
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Hiện toàn bộ route API nằm trong một file duy nhất, nên khi nhiều người (hoặc nhiều phiên Claude) làm các làn khác nhau song song, họ cùng sửa một chỗ và dễ xung đột. Hạng mục này chia điểm đăng ký route thành từng phần riêng cho mỗi làn của lộ trình; phần chung chỉ gọi lần lượt các phần đó. Đây là việc chuẩn bị nền, không thêm hay đổi hành vi nào mà người dùng cuối thấy.

## Kịch bản & luồng người dùng

### Luồng chính

Một lập trình viên làm hạng mục thuộc một làn (ví dụ menu) chỉ cần thêm route vào phần riêng của làn đó, không phải chạm vào phần của làn khác hay phần chung.

### Kịch bản chấp nhận

1. **Given** danh sách route trước khi tách **When** tách xong và liệt kê lại **Then** danh sách route giống hệt (cùng đường dẫn, phương thức, tên).
2. **Given** ứng dụng đã tách **When** gọi `GET /api/health` **Then** vẫn trả trạng thái ok như trước.
3. **Given** danh sách làn trong `docs/lo-trinh.md` (A, B, C, D, E, F, H, S, K, G, RT, R, Q, P) **When** xem cấu trúc mã nguồn **Then** mỗi làn có đúng một phần route riêng, hiện đang rỗng.
4. **Given** một làn thêm route mới **When** chỉ sửa phần riêng của làn đó **Then** route xuất hiện mà không phải sửa phần của làn khác.

### Trường hợp biên

- Phần rỗng của làn không được làm phát sinh route, cảnh báo hay lỗi khi khởi động.
- Route kiểm tra sức khỏe (`/health`) không thuộc làn nào, giữ ở phần chung.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI giữ nguyên toàn bộ route hiện có (danh sách route không đổi).
- **FR-002**: Mỗi làn trong lộ trình (A, B, C, D, E, F, H, S, K, G, RT, R, Q, P) PHẢI có một phần đăng ký route riêng, ban đầu rỗng.
- **FR-003**: Phần đăng ký route chung PHẢI chỉ gọi lần lượt phần của từng làn, không chứa route nghiệp vụ.
- **FR-004**: Thêm route vào một làn PHẢI chỉ cần sửa phần của làn đó.
- **FR-005**: Quy ước đặt tên phần của từng làn PHẢI được ghi lại để các hạng mục sau theo cùng một cách.

## Tiêu chí thành công

- **SC-001**: So sánh danh sách route trước và sau khi tách cho kết quả giống 100%.
- **SC-002**: Mọi bài kiểm tra tự động hiện có vẫn qua.
- **SC-003**: 14/14 làn có phần route riêng.
- **SC-004**: Hai làn khác nhau thêm route cùng lúc không sửa chung file nghiệp vụ nào.

## Giả định

- Mỗi làn là một module con của `routes/api`, đặt tên tiếng Anh (ví dụ `menu`, `orders`) như gợi ý trong `docs/lo-trinh.md`.
- Route `/health` ở lại phần chung.
- Các làn gộp nhiều bảng (ví dụ A: tài khoản & phân quyền) dùng một module duy nhất cho cả làn.

## Ngoài phạm vi

- Thêm route nghiệp vụ mới, middleware, xác thực.
- Tách route kênh broadcasting (`channels.rs`).
- Tách route phía frontend (hạng mục N-15).
