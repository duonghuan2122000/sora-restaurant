# Đặc tả tính năng: Nhóm tùy chọn món ăn (option_groups, options)

**Mã PBI**: C-09
**Hạng mục lộ trình**: C-09
**Ngày tạo**: 2026-12-06
**Trạng thái**: Nháp

## Mô tả tổng quan

Owner cần tạo và quản lý các **nhóm tùy chọn** (vd. "Mức đường", "Mức đá", "Size") dùng chung cho nhiều món, mỗi nhóm có các **lựa chọn** cụ thể (vd. "50%", "70%", "100%") kèm giá cộng thêm và trạng thái còn/hết hàng. Đây là nền tảng dữ liệu để sau này gắn nhóm tùy chọn vào món (C-11) và hiển thị cho khách chọn khi gọi món (C-10).

## Kịch bản & luồng người dùng

### Luồng chính

1. Owner tạo một nhóm tùy chọn mới: đặt tên, kiểu chọn (chọn 1 hoặc chọn nhiều), số lượng chọn tối thiểu/tối đa.
2. Owner thêm các lựa chọn vào nhóm: tên lựa chọn, giá cộng thêm (có thể bằng 0), thứ tự hiển thị.
3. Owner sửa tên nhóm, ngưỡng chọn, hoặc thêm/sửa/xóa/sắp xếp lại lựa chọn trong nhóm.
4. Owner đánh dấu một lựa chọn là hết hàng (sold out) khi nguyên liệu hết, hoặc mở bán lại.
5. Owner xóa (mềm) một nhóm tùy chọn hoặc một lựa chọn không dùng nữa.
6. Owner xem danh sách tất cả nhóm tùy chọn cùng các lựa chọn bên trong, để tái sử dụng cho nhiều món.

### Kịch bản chấp nhận

1. Owner tạo nhóm "Mức đường" kiểu chọn 1, bắt buộc (min=1, max=1) → nhóm được tạo, chưa có lựa chọn nào.
2. Owner thêm lựa chọn "0%", "50%", "100%" vào nhóm "Mức đường", mỗi lựa chọn giá cộng thêm 0đ → 3 lựa chọn xuất hiện theo đúng thứ tự đã nhập.
3. Owner tạo nhóm "Topping" kiểu chọn nhiều, không bắt buộc (min=0, max=3) và thêm lựa chọn "Trân châu" giá cộng thêm 5.000đ → lưu thành công.
4. Owner đặt max_select nhỏ hơn số lựa chọn tối thiểu nghiệp vụ hợp lý (vd. max=0 với kiểu bắt buộc) → hệ thống báo lỗi dữ liệu không hợp lệ, không lưu.
5. Owner đánh dấu lựa chọn "Trân châu" là hết hàng → lựa chọn vẫn hiển thị trong danh sách quản lý nhưng có cờ hết hàng.
6. Owner xóa nhóm tùy chọn đang có lựa chọn bên trong → nhóm và các lựa chọn bên trong bị ẩn (xóa mềm), không hiện trong danh sách quản lý nữa nhưng dữ liệu được giữ lại.
7. Owner sửa thứ tự hiển thị của các lựa chọn trong một nhóm → thứ tự được lưu và phản ánh lại khi xem danh sách.

### Trường hợp biên

- Tên nhóm tùy chọn hoặc tên lựa chọn để trống hoặc quá dài → báo lỗi, không lưu.
- min_select lớn hơn max_select → báo lỗi, không lưu.
- min_select = 0 nghĩa là không bắt buộc chọn; min_select ≥ 1 nghĩa là bắt buộc chọn.
- Giá cộng thêm là số âm → báo lỗi (giá cộng thêm phải ≥ 0, là số nguyên VNĐ).
- Xóa một lựa chọn đang được món nào đó tham chiếu (qua C-11, ngoài phạm vi hạng mục này) vẫn cho xóa mềm, không ảnh hưởng đơn đã lưu snapshot cũ.
- Tên nhóm tùy chọn có thể trùng nhau giữa các nhóm khác nhau (không yêu cầu duy nhất), vì mục đích dùng chung cho nhiều món khác nhau.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho Owner tạo nhóm tùy chọn với tên, kiểu chọn (số lượng chọn tối thiểu `min_select`, tối đa `max_select`).
- **FR-002**: Hệ thống PHẢI cho Owner xem danh sách nhóm tùy chọn kèm các lựa chọn bên trong (chưa xóa).
- **FR-003**: Hệ thống PHẢI cho Owner sửa tên và ngưỡng chọn (min/max) của một nhóm tùy chọn đã tồn tại.
- **FR-004**: Hệ thống PHẢI cho Owner xóa mềm một nhóm tùy chọn; nhóm và các lựa chọn bên trong không còn hiện trong danh sách quản lý nhưng vẫn giữ lại trong dữ liệu.
- **FR-005**: Hệ thống PHẢI cho Owner thêm một lựa chọn vào nhóm tùy chọn với tên, giá cộng thêm (số nguyên VNĐ ≥ 0) và thứ tự hiển thị.
- **FR-006**: Hệ thống PHẢI cho Owner sửa tên, giá cộng thêm, thứ tự của một lựa chọn đã tồn tại.
- **FR-007**: Hệ thống PHẢI cho Owner đánh dấu một lựa chọn là hết hàng hoặc còn hàng.
- **FR-008**: Hệ thống PHẢI cho Owner xóa mềm một lựa chọn; lựa chọn không còn hiện trong danh sách quản lý nhưng vẫn giữ lại trong dữ liệu.
- **FR-009**: Hệ thống PHẢI từ chối lưu nhóm tùy chọn khi: tên rỗng/quá dài, min_select > max_select, min_select hoặc max_select âm.
- **FR-010**: Hệ thống PHẢI từ chối lưu lựa chọn khi: tên rỗng/quá dài, giá cộng thêm âm hoặc không phải số nguyên.
- **FR-011**: Hệ thống PHẢI chỉ cho vai trò Owner thực hiện các hành động tạo/sửa/xóa nhóm tùy chọn và lựa chọn ở hạng mục này (menu dùng chung, không theo chi nhánh).
- **FR-012**: Hệ thống PHẢI ghi nhật ký khi tạo/sửa/xóa nhóm tùy chọn hoặc lựa chọn, theo cùng chuẩn ghi nhật ký `menu_item.*` đã có.

## Tiêu chí thành công

- **SC-001**: Owner tạo được một nhóm tùy chọn mới và thêm tối thiểu 2 lựa chọn vào nhóm trong một lượt thao tác, không gặp lỗi.
- **SC-002**: 100% yêu cầu tạo/sửa nhóm tùy chọn hoặc lựa chọn vi phạm ràng buộc dữ liệu (tên rỗng, min>max, giá âm...) đều bị từ chối với thông báo lỗi rõ ràng.
- **SC-003**: Một nhóm tùy chọn dùng chung hiển thị đúng và đầy đủ các lựa chọn của nó khi tra cứu lại, kể cả sau khi sắp xếp lại thứ tự.
- **SC-004**: Xóa mềm một nhóm tùy chọn hoặc lựa chọn khiến nó biến mất khỏi danh sách quản lý ngay lập tức mà không mất dữ liệu lịch sử.

## Thực thể chính

- **Nhóm tùy chọn (option_groups)**: tên, số lượng chọn tối thiểu, số lượng chọn tối đa, có thể dùng chung cho nhiều món.
- **Lựa chọn (options)**: thuộc một nhóm tùy chọn, có tên, giá cộng thêm, trạng thái còn/hết hàng, thứ tự hiển thị.

## Giả định

- Hạng mục này chỉ xử lý dữ liệu dùng chung (menu chung do Owner quản lý); việc gắn nhóm tùy chọn vào từng món cụ thể thuộc hạng mục C-11, việc hết tùy chọn theo chi nhánh thuộc hạng mục E-07 — không làm trong phạm vi này.
- Độ dài tối đa tên nhóm/tên lựa chọn áp dụng quy ước đã dùng cho tên danh mục/món (1–60 ký tự) để nhất quán với phần còn lại của hệ thống.
- "Hết hàng" (sold_out) ở cấp lựa chọn trong hạng mục này là cờ chung toàn hệ thống, chưa phân theo chi nhánh.

## Ngoài phạm vi

- Gắn nhóm tùy chọn vào món ăn cụ thể (C-11).
- Giao diện người dùng hiển thị/chọn tùy chọn cho khách hoặc Owner (C-10).
- Hết tùy chọn theo từng chi nhánh (E-07).
