# Đặc tả tính năng: Nhân bản món

**Mã PBI**: C-15
**Hạng mục lộ trình**: C-15
**Ngày tạo**: 2026-12-07
**Trạng thái**: Nháp

## Mô tả tổng quan

Owner nhân bản một món trong menu chung để tạo nhanh món tương tự, không phải khai báo lại từ đầu. Món mới giữ toàn bộ thông tin (giá, mô tả, ảnh, nhãn, trạm, khung giờ) và các nhóm tùy chọn đang gắn vào món gốc (C-11), tên tự thêm hậu tố "(bản sao)".

## Kịch bản & luồng người dùng

### Luồng chính

Owner đang ở màn quản trị món (`/admin/menu/items`), bấm "Nhân bản" trên một món → hệ thống tạo một món mới cùng danh mục, tên là `"<tên gốc> (bản sao)"`, sao toàn bộ thuộc tính và danh sách nhóm tùy chọn đã gắn (giữ đúng thứ tự) → món mới hiện ngay trong danh sách, trạng thái Đang bán, xếp cuối danh mục, Owner có thể sửa tiếp.

### Kịch bản chấp nhận

1. Món gốc có giá, mô tả, ảnh, nhãn, khung giờ và 2 nhóm tùy chọn đã gắn → nhân bản → món mới có đủ các trường đó và 2 nhóm tùy chọn gắn đúng thứ tự cũ.
2. Tên gốc đã dài gần tới 80 ký tự → thêm hậu tố " (bản sao)" vượt quá 80 ký tự → hệ thống báo lỗi rõ ràng, không tạo món mới.
3. Nhân bản liên tiếp nhiều lần cùng một món gốc → mỗi lần vẫn ra tên `"<tên gốc> (bản sao)"` (trùng tên được cho phép vì đây là món mới độc lập, không phải giới hạn trùng tên theo nghiệp vụ 4.2 — tên chỉ cấm trùng khi người dùng tự đặt lại giống món khác đã có, nhân bản tạo lần đầu không bị chặn bởi hậu tố cố định).
4. Món gốc không tồn tại hoặc đã xóa → báo lỗi không tìm thấy, không tạo gì.
5. Vai trò khác Owner thực hiện → bị từ chối, không tạo món mới.

### Trường hợp biên

- Món gốc chưa gắn nhóm tùy chọn nào → món mới cũng không có nhóm nào, không lỗi.
- Món gốc là món riêng chi nhánh (không thuộc phạm vi C-15, xem Ngoài phạm vi) → không áp dụng.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho Owner tạo một món mới sao chép toàn bộ thuộc tính của một món đang có trong menu chung (danh mục, giá, giá gốc, mô tả, ảnh, nhãn, trạm chế biến, khung giờ bán), riêng tên là tên gốc kèm hậu tố `" (bản sao)"`.
- **FR-002**: Món mới PHẢI ở trạng thái Đang bán và xếp ở cuối cùng danh mục, không phụ thuộc trạng thái hay thứ tự của món gốc.
- **FR-003**: Hệ thống PHẢI sao chép toàn bộ nhóm tùy chọn đang gắn vào món gốc (C-11) sang món mới, giữ đúng thứ tự; món mới và món gốc dùng chung định nghĩa nhóm (không tạo nhóm tùy chọn mới).
- **FR-004**: Nếu tên sau khi thêm hậu tố vượt quá độ dài cho phép của tên món (nghiệp vụ 4.2), hệ thống PHẢI báo lỗi và không tạo món mới.
- **FR-005**: Nhân bản món gốc không tồn tại hoặc đã bị xóa mềm PHẢI báo lỗi không tìm thấy.
- **FR-006**: Chỉ Owner được nhân bản món; vai trò khác hoặc chưa đăng nhập PHẢI bị từ chối.
- **FR-007**: Hành động nhân bản PHẢI được ghi lại trong nhật ký hoạt động (audit) như các thay đổi món khác.

## Tiêu chí thành công

- **SC-001**: Owner tạo được một món tương tự món có sẵn (đủ thông tin + nhóm tùy chọn) trong một lần bấm, không phải nhập lại từng trường.
- **SC-002**: 100% nhóm tùy chọn của món gốc có mặt đúng thứ tự ở món mới ngay sau khi nhân bản.
- **SC-003**: Tên món mới luôn nhận diện được là bản sao của món nào (hậu tố cố định, không gây nhầm với món khác).

## Giả định

- "Nhân bản" áp dụng cho món thuộc menu chung (chưa làm món riêng chi nhánh — thuộc phạm vi hạng mục khác); giá/ảnh ghi đè theo chi nhánh của món gốc không được sao sang món mới vì món mới là một món độc lập, chưa có ghi đè nào.
- Hậu tố cố định `" (bản sao)"` không đổi theo số lần nhân bản (không đánh số (2), (3)...) — đúng tiêu chí xong trong docs/lo-trinh.md ("Tên thêm \"(bản sao)\"").
- Nhân bản không sao lịch sử giá, không sao log/audit của món gốc.

## Ngoài phạm vi

- Nhân bản món riêng chi nhánh (Manager đề xuất).
- Nhân bản nhiều món cùng lúc (hàng loạt).
- Tùy chỉnh tên/giá trước khi tạo bản sao — Owner sửa sau khi đã tạo.
