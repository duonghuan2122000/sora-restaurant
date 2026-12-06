# Đặc tả tính năng: Danh sách món của menu chung

**Mã PBI**: C-06
**Hạng mục lộ trình**: C-06
**Ngày tạo**: 2026-12-06
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Chủ chuỗi (Owner) xem toàn bộ món của menu chung trên một màn hình, có thể lọc theo danh mục và trạng thái (Đang bán / Tạm hết / Ẩn), tìm theo tên để tìm nhanh một món. Hạng mục chỉ gồm màn danh sách (chỉ đọc) và các bộ lọc; form tạo/sửa món (C-07), đổi trạng thái nhanh (C-05 đã có API, màn hết món ở mục 4.4 làm ở hạng mục riêng), xóa món, kéo thả sắp thứ tự và ghi đè theo chi nhánh nằm ngoài phạm vi.

Nghiệp vụ: `docs/nghiep-vu.md` mục 4.2 (bảng trường món, trạng thái, xóa mềm) và mục 4.1 (danh mục). Dữ liệu lấy từ API danh sách món đã có ở C-05 (`GET /menu/items?category_id=&status=&q=`) và danh sách danh mục đã có ở C-01/C-02.

## Kịch bản & luồng người dùng

### Luồng chính

1. Owner mở `/admin/menu/items` → thấy tất cả món chưa xóa của menu chung, sắp theo danh mục rồi thứ tự hiển thị.
2. Owner chọn một danh mục → chỉ còn món của danh mục đó.
3. Owner chọn trạng thái → chỉ còn món đúng trạng thái đó.
4. Owner gõ tên món → danh sách thu hẹp theo chuỗi tìm (không phân biệt hoa thường, có dấu).
5. Owner xóa bộ lọc → quay về toàn bộ món.

### Kịch bản chấp nhận

1. **Given** menu có món ở 2 danh mục **When** mở màn **Then** thấy đủ món, mỗi dòng có tên, danh mục, giá (định dạng VNĐ), trạm, trạng thái.
2. **Given** danh sách đang hiển thị **When** chọn danh mục "Đồ uống" **Then** chỉ còn món thuộc "Đồ uống"; gọi API với `category_id`.
3. **Given** chọn trạng thái "Tạm hết" **When** áp dụng **Then** chỉ còn món `sold_out`; gọi API với `status=sold_out`.
4. **Given** gõ "phở" **When** áp dụng **Then** chỉ còn món có tên chứa "phở" (không phân biệt hoa thường); gọi API với `q=phở`.
5. **Given** đặt nhiều bộ lọc cùng lúc **When** áp dụng **Then** kết quả thỏa đồng thời mọi bộ lọc (AND).
6. **Given** không có món nào khớp **When** áp dụng bộ lọc **Then** hiện thông báo "Không có món nào khớp bộ lọc" kèm nút xóa bộ lọc; không hiện thông báo "chưa có món" nếu menu vốn có món.
7. **Given** menu chưa có món nào **When** mở màn **Then** hiện "Chưa có món nào" (chưa có nút thêm món vì form thuộc C-07).
8. **Given** API lỗi **When** tải danh sách **Then** hiện lỗi kèm nút "Thử lại"; bộ lọc vẫn giữ giá trị đã chọn.
9. **Given** người dùng là Manager, Staff hoặc Kitchen **When** cố vào `/admin/menu/items` **Then** bị chuyển về `/admin` (giống màn danh mục).

### Trường hợp biên

- Chuỗi tìm rỗng hoặc chỉ khoảng trắng → coi như không lọc theo tên, không gửi `q`.
- Ký tự `%` và `_` trong chuỗi tìm được tìm đúng nghĩa (BE đã escape).
- Món giá 0 hiển thị "0 đ" (món tặng kèm), không ẩn.
- Món có giá gốc: hiện giá gốc gạch ngang bên cạnh giá bán.
- Bộ lọc danh mục chỉ liệt kê danh mục chưa xóa; danh mục đang ẩn vẫn được liệt kê (vì món trong đó vẫn tồn tại).

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI hiển thị danh sách món chưa xóa của menu chung, lấy từ API danh sách món, theo đúng thứ tự máy chủ trả về.
- **FR-002**: Hệ thống PHẢI cung cấp bộ lọc theo danh mục, lựa chọn từ danh sách danh mục chưa xóa, kèm tùy chọn "Tất cả danh mục".
- **FR-003**: Hệ thống PHẢI cung cấp bộ lọc theo trạng thái với 3 giá trị hiển thị tiếng Việt: Đang bán (`on_sale`), Tạm hết (`sold_out`), Ẩn (`hidden`), kèm "Tất cả trạng thái".
- **FR-004**: Hệ thống PHẢI cung cấp ô tìm theo tên; chuỗi đã cắt khoảng trắng đầu/cuối được gửi làm `q`; chuỗi rỗng không gửi.
- **FR-005**: Các bộ lọc PHẢI kết hợp với nhau (AND) và mỗi lần đổi bộ lọc PHẢI tải lại danh sách từ máy chủ (lọc phía máy chủ, không lọc lại trên trình duyệt).
- **FR-006**: Mỗi dòng món PHẢI hiện: tên, tên danh mục, giá bán (định dạng VNĐ qua `formatVnd`), giá gốc nếu có, trạm (Bếp/Bar/Quầy), trạng thái (nhãn tiếng Việt).
- **FR-007**: Khi không có món nào khớp bộ lọc, PHẢI phân biệt với trường hợp menu trống và có nút xóa bộ lọc.
- **FR-008**: Khi tải lỗi, PHẢI hiện thông báo lỗi và nút "Thử lại"; không xóa bộ lọc đang chọn.
- **FR-009**: Màn PHẢI chỉ dành cho Owner: mục điều hướng chỉ hiện cho Owner và route chặn vai trò khác (theo cơ chế `ownerOnly` có sẵn).
- **FR-010**: Màn PHẢI chỉ đọc: không có thao tác sửa, xóa, đổi trạng thái trong hạng mục này.

## Tiêu chí thành công

- **SC-001**: Owner tìm được một món bất kỳ trong menu bằng tên hoặc lọc trong không quá 3 thao tác.
- **SC-002**: Mọi tổ hợp bộ lọc trả về đúng tập món thỏa điều kiện (kiểm bằng test với dữ liệu mẫu có đủ 3 trạng thái và 2 danh mục).
- **SC-003**: Người không phải Owner không vào được màn này và không thấy mục điều hướng tới nó.
- **SC-004**: Trạng thái rỗng, không khớp và lỗi đều có thông báo rõ ràng, không để màn trống trơn.

## Thực thể chính

- **Món (menu item)**: đọc từ API danh sách; các trường dùng: id, danh mục, tên, giá, giá gốc, trạm, trạng thái, nhãn.
- **Danh mục**: dùng để liệt kê bộ lọc và hiển thị tên danh mục cho từng món.

## Giả định

- Màn danh sách món là màn quản trị chỉ Owner (theo mục 2 và cách làm của màn danh mục C-02); Manager chưa được xem danh sách menu chung trong hạng mục này.
- Lọc theo nhãn, theo trạm và phân trang không nằm trong phạm vi; API hiện trả toàn bộ món khớp nên không cần phân trang ở mức MVP của màn này.
- Nhãn tiếng Việt của trạng thái và trạm được đặt cố định trong FE (`Đang bán`, `Tạm hết`, `Ẩn`; `Bếp`, `Bar`, `Quầy`), khớp bảng ở mục 4.2.
- Ô tìm kiếm gửi yêu cầu ngay khi thay đổi (không debounce) để đơn giản; dữ liệu nhỏ (vài trăm món) nên chấp nhận được.

## Ngoài phạm vi

- Form tạo/sửa món (C-07), ảnh (C-08), nhóm tùy chọn (C-10).
- Đổi trạng thái nhanh từ danh sách và màn báo hết món (mục 4.4).
- Xóa mềm món, kéo thả sắp thứ tự, nhân bản món.
- Ghi đè theo chi nhánh và món riêng chi nhánh.
- Phân trang, xuất dữ liệu, lọc theo nhãn hoặc trạm.
