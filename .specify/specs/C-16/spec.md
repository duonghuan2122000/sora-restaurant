# Đặc tả tính năng: Áp dụng món mới cho tất cả hoặc một số chi nhánh

**Mã PBI**: C-16
**Hạng mục lộ trình**: C-16
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Khi Owner tạo một món mới trong menu chung, Owner chọn phạm vi áp dụng: tất cả chi nhánh (mặc định) hoặc chỉ một số chi nhánh được chọn. Món vẫn thuộc menu chung; các chi nhánh không được chọn không thấy món đó trên menu của mình (tương đương đang tắt bán tại chi nhánh đó) cho tới khi Owner bật lại ở màn Menu tại chi nhánh.

## Kịch bản & luồng người dùng

### Luồng chính

Owner mở `/admin/menu/items`, bấm "Thêm món", nhập thông tin món như bình thường. Ở phần "Áp dụng cho chi nhánh", mặc định chọn "Tất cả chi nhánh"; nếu muốn giới hạn, Owner chọn "Chỉ một số chi nhánh" rồi tích các chi nhánh muốn bán món. Bấm Lưu → món được tạo trong menu chung và chỉ hiện ở các chi nhánh được chọn; món biến mất ngay ở các chi nhánh khác.

### Kịch bản chấp nhận

1. **Given** Owner tạo món mới và không đổi lựa chọn phạm vi **When** bấm Lưu **Then** món được áp dụng cho tất cả chi nhánh hiện có (mặc định tất cả).
2. **Given** chuỗi có chi nhánh A và B, **When** Owner tạo món mới chọn "Chỉ một số chi nhánh" và chỉ tích A **Then** món hiện trong menu của A, không hiện trong menu của B; ở màn Menu tại chi nhánh B, món được đánh dấu đang tắt bán và Owner có thể bật lại sau.
3. **Given** Owner chọn "Chỉ một số chi nhánh" nhưng không tích chi nhánh nào **When** bấm Lưu **Then** hệ thống báo lỗi yêu cầu chọn ít nhất một chi nhánh và không tạo món.
4. **Given** Owner đang sửa một món đã có **When** mở form sửa **Then** không hiện lựa chọn phạm vi chi nhánh (phạm vi chỉ hỏi khi tạo món mới); sửa món không làm đổi việc món đang bật/tắt ở các chi nhánh.

### Trường hợp biên

- Chuỗi chưa có chi nhánh nào: chọn "Tất cả chi nhánh" vẫn lưu được (món chờ sẵn, chi nhánh tạo sau mặc định bán món này như hành vi hiện có).
- Danh sách chi nhánh tải không được: form vẫn mặc định "Tất cả chi nhánh" và báo nhẹ để Owner thử lại; không chặn lưu với mặc định.
- Chi nhánh đang tạm đóng vẫn hiện trong danh sách chọn; không chọn thì món cũng tắt ở chi nhánh đó khi mở lại.

## Yêu cầu chức năng

- **FR-001**: Khi tạo món mới trong menu chung, Owner PHẢI chọn được phạm vi áp dụng: tất cả chi nhánh hoặc một số chi nhánh được chỉ định; mặc định là tất cả chi nhánh.
- **FR-002**: Món mới áp dụng cho tất cả chi nhánh PHẢI hiển thị bán tại mọi chi nhánh như hành vi trước đây (không tạo ngoại lệ nào).
- **FR-003**: Món mới chỉ áp dụng cho một số chi nhánh PHẢI hiển thị bán ở đúng các chi nhánh được chọn và không hiển thị ở mọi chi nhánh hiện có khác; ở các chi nhánh đó món ở trạng thái tắt bán và Owner/Manager vẫn bật lại được bằng chức năng Menu tại chi nhánh (E-02).
- **FR-004**: Nếu chọn phạm vi "một số chi nhánh" mà không chọn chi nhánh nào, hoặc danh sách chi nhánh không hợp lệ/không tồn tại, hệ thống PHẢI từ chối và không tạo món.
- **FR-005**: Chỉ Owner được tạo món kèm phạm vi chi nhánh; vai trò khác bị từ chối như quyền tạo món hiện có.
- **FR-006**: Món mới vẫn được ghi nhật ký hoạt động (`menu_item.create`) như trước.

## Tiêu chí thành công

- **SC-001**: Owner tạo món mới chỉ trong 1 lần Lưu, không phải tạo món rồi tắt thủ công từng chi nhánh không bán.
- **SC-002**: 100% chi nhánh không được chọn không thấy món mới trong menu khách ngay sau khi lưu.
- **SC-003**: Mặc định (không đổi lựa chọn) cho kết quả giống hệt hành vi tạo món trước đây ở mọi chi nhánh.

## Thực thể chính

- **Món ăn (menu_items)**: món chung thuộc thương hiệu, có danh mục, giá, trạng thái, khung giờ như hiện có.
- **Ghi đè theo chi nhánh (branch_item_overrides)**: trạng thái bật/tắt bán món tại từng chi nhánh; thiếu bản ghi = đang bán (mặc định).

## Giả định

- Phạm vi chi nhánh chỉ hỏi khi tạo món mới trong menu chung; chuyển chi nhánh sau khi tạo thực hiện qua màn "Menu tại chi nhánh" (E-02) đã có.
- "Một số chi nhánh" có nghĩa là mọi chi nhánh hiện có khác đều tắt bán món đó; Owner có thể bật lại bất kỳ lúc nào.
- Nhân bản món (C-15) và món riêng chi nhánh không thuộc phạm vi hạng mục này.

## Ngoài phạm vi

- Sửa phạm vi chi nhánh của món đã tạo ngay trong form sửa món (dùng màn Menu tại chi nhánh).
- Chọn phạm vi khi nhân bản món.
- Chi nhánh tạo sau tự động tắt món (giữ hành vi mặc định đang bán).
