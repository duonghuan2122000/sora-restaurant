# Đặc tả tính năng: API tạo bàn hàng loạt

**Mã PBI**: D-04
**Hạng mục lộ trình**: D-04
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Chủ chuỗi hoặc quản lý chi nhánh cần tạo nhanh nhiều bàn cùng lúc (ví dụ B01–B20) thay vì tạo từng bàn. Hệ thống nhận một danh sách tên bàn cho một khu vực của chi nhánh, kiểm tra toàn bộ lô, và chỉ tạo khi mọi tên hợp lệ và không trùng. Mỗi bàn tạo ra có token QR ngẫu nhiên riêng.

## Kịch bản & luồng người dùng

### Luồng chính

**Given** người dùng có vai trò Owner hoặc Manager được gán chi nhánh, **When** gửi danh sách tên bàn (không trùng, không trùng với bàn đã có) cho một khu vực của chi nhánh đó, **Then** hệ thống tạo tất cả bàn, mỗi bàn có token QR riêng, và trả về danh sách bàn vừa tạo với mã HTTP 201.

### Kịch bản chấp nhận

1. **Given** chi nhánh chưa có bàn nào, **When** tạo lô `["B01", …, "B20"]` cho khu vực hợp lệ, **Then** tạo đủ 20 bàn, mỗi bàn có `qr_token` ≥ 12 ký tự chữ-số, khác nhau giữa các bàn.
2. **Given** chi nhánh đã có bàn tên `B05`, **When** tạo lô chứa `B05`, **Then** trả 422, thông báo nêu rõ tên `B05` bị trùng, và không tạo bàn nào trong lô (kể cả các tên hợp lệ khác).
3. **Given** lô chứa hai tên `B03` và `b03`, **When** gửi lô, **Then** trả 422 nêu rõ trùng trong lô, không tạo bàn nào.
4. **Given** lô có tên vượt 30 ký tự hoặc rỗng sau khi cắt khoảng trắng, **When** gửi lô, **Then** trả 422 nêu rõ tên lỗi, không tạo bàn nào.
5. **Given** `area_id` không thuộc chi nhánh, **When** gửi lô, **Then** trả 422, không tạo bàn nào.
6. **Given** người dùng là Staff hoặc Kitchen, **When** gọi endpoint, **Then** bị từ chối theo nhóm quyền quản lý như các route bàn khác.
7. **Given** lô tạo thành công, **Then** ghi một bản ghi audit mỗi bàn với hành động `table.create` (cùng định dạng các endpoint bàn khác).

### Trường hợp biên

- Lô rỗng hoặc vượt giới hạn số bàn trong một lần gửi → 422.
- Lỗi ghi DB giữa chừng → rollback toàn bộ, không có bàn nào và không có audit nào được ghi.
- Số ghế của cả lô dùng mặc định như khi tạo bàn lẻ (4) — không nhận từng số ghế riêng trong phạm vi này.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cung cấp endpoint `POST /branches/{branch}/tables/bulk`, đặt trong nhóm route Manager có `require_branch`, cạnh các route bàn hiện có.
- **FR-002**: Body PHẢI gồm `area_id` (bắt buộc) và `names` (mảng tên bàn, bắt buộc, không rỗng).
- **FR-003**: Mỗi tên PHẢI được làm sạch như tên bàn lẻ (cắt khoảng trắng, 1–30 ký tự).
- **FR-004**: Tên trùng được xác định không phân biệt chữ hoa/thường, cả với bàn đã tồn tại trong chi nhánh lẫn trong chính lô.
- **FR-005**: Nếu có bất kỳ lỗi tên, trùng tên, hoặc khu vực không hợp lệ, hệ thống PHẢI trả 422 với thông tin nêu rõ tên nào lỗi/trùng, và KHÔNG tạo bàn nào.
- **FR-006**: Việc tạo PHẢI nằm trong một transaction: hoặc tạo đủ cả lô, hoặc không tạo gì.
- **FR-007**: Mỗi bàn PHẢI có token QR ngẫu nhiên ≥ 12 ký tự, sinh theo cùng cách với D-03, không nhận từ client.
- **FR-008**: Thành công PHẢI trả 201 kèm danh sách bàn vừa tạo.
- **FR-009**: Mỗi bàn được tạo PHẢI có một bản ghi audit `table.create` gắn người thực hiện và chi nhánh.

## Tiêu chí thành công

- **SC-001**: Một lô 20 tên hợp lệ được tạo trong một lần gọi, và không có bàn nào bị tạo thiếu.
- **SC-002**: Mọi lô có tên trùng hoặc lỗi đều không làm thay đổi dữ liệu bàn của chi nhánh.
- **SC-003**: Thông báo lỗi nêu đúng tên bàn gây lỗi/trùng, để người dùng sửa ngay mà không phải đoán.

## Thực thể chính

- **Bàn (table)**: thuộc một chi nhánh và một khu vực; có tên, số ghế, token QR, trạng thái bật/tắt (đã có từ D-03).

## Giả định

- Body dùng danh sách tên tường minh; việc sinh dãy B01–B20 là trách nhiệm của màn hình ở D-05.
- Số ghế và trạng thái bật/tắt của cả lô dùng mặc định như tạo bàn lẻ (4 ghế, bật).
- Giới hạn số bàn một lô: 50 để tránh lô quá lớn trong một transaction (quyết định tự chọn, ghi trong wiki-note).
- Quy tắc trùng tên và khu vực dùng lại `rules` của D-03 (`app/be/src/services/tables.rs`).
- Không cần chỉnh sửa giao diện trong hạng mục này.

## Ngoài phạm vi

- Màn hình hộp thoại tạo hàng loạt (D-05).
- Đổi số ghế/khu vực theo từng bàn trong lô.
- Sinh/in QR (các mục khác của lộ trình).
