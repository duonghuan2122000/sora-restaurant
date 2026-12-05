# Đặc tả tính năng: Tạo và sửa món ăn của menu chung

**Mã PBI**: C-04
**Hạng mục lộ trình**: C-04
**Ngày tạo**: 2026-12-05
**Trạng thái**: Đã hoàn thành

## Mô tả tổng quan

Owner tạo món mới và sửa món có sẵn trong menu chung, mọi dữ liệu nhập vào được kiểm tra theo bảng quy tắc món (nghiệp vụ 4.2) để menu không có món sai giá, trùng tên hay mô tả quá dài. Hạng mục chỉ gồm tạo, sửa và xem một món; danh sách/lọc, xóa mềm, đổi trạng thái nhanh (C-05), ảnh, nhóm tùy chọn, ghi đè theo chi nhánh và màn hình quản trị nằm ngoài phạm vi.

Nghiệp vụ: `docs/nghiep-vu.md` mục 4.2.

## Kịch bản & luồng người dùng

### Luồng chính

1. Owner gửi thông tin món (danh mục, tên, giá, trạm chế biến, và các trường tùy chọn) → món được tạo, nằm cuối danh mục, trả lại đầy đủ thông tin món.
2. Owner xem một món theo mã.
3. Owner sửa một hay nhiều trường của món (kể cả chuyển danh mục) → trường không gửi giữ nguyên; kết quả được kiểm tra lại như khi tạo.
4. Dữ liệu sai bị từ chối kèm thông báo lỗi chỉ rõ trường sai; không có gì được lưu.

### Kịch bản chấp nhận

1. **Given** danh mục tồn tại **When** tạo món "Phở bò", giá 55.000, trạm Bếp **Then** món được tạo, trạng thái mặc định Đang bán, giá là số nguyên.
2. **Given** món tạo thành công **When** xem lại **Then** thấy đúng các trường đã nhập, thứ tự cuối danh mục.
3. **Given** tên rỗng hoặc dài hơn 80 ký tự **When** tạo/sửa **Then** bị từ chối, lỗi ở trường tên.
4. **Given** danh mục đã có món "Phở bò" **When** tạo/sửa món khác trong cùng danh mục thành "phở BÒ" **Then** bị từ chối (trùng, không phân biệt hoa thường); cùng tên ở danh mục khác, hoặc tên của món đã xóa, được chấp nhận; sửa món giữ nguyên tên chính nó không bị coi là trùng.
5. **Given** giá nhập 55.400 **When** lưu **Then** giá lưu 55.000 (làm tròn tới bội số 1.000 gần nhất, 55.500 lên 56.000); giá 0 hợp lệ; giá âm hoặc không phải số nguyên bị từ chối.
6. **Given** giá bán 55.000 **When** nhập giá gốc 55.000 hoặc nhỏ hơn **Then** bị từ chối; giá gốc 70.000 chấp nhận; bỏ trống giá gốc hợp lệ. So sánh dùng giá đã làm tròn.
7. **Given** mô tả dài hơn 300 ký tự **When** lưu **Then** bị từ chối; đúng 300 ký tự được chấp nhận.
8. **Given** trạm, trạng thái, nhãn ngoài danh sách cho phép, hoặc danh mục không tồn tại/đã xóa **When** lưu **Then** bị từ chối.
9. **Given** người dùng không phải Owner hoặc chưa đăng nhập **When** gọi tạo/sửa/xem **Then** bị từ chối theo quyền.
10. **Given** món đã có giá gốc **When** chỉ sửa giá bán thành giá không còn nhỏ hơn giá gốc **Then** bị từ chối (kiểm tra trên dữ liệu sau khi gộp).

### Trường hợp biên

- Khoảng trắng đầu/cuối tên được bỏ trước khi kiểm độ dài và trùng; tên toàn khoảng trắng coi là rỗng.
- Độ dài tính theo ký tự (có dấu tiếng Việt), không theo byte.
- Sửa/xem món không tồn tại hoặc đã xóa → 404.
- Xóa giá gốc khi sửa bằng cách gửi null.
- Khung giờ bán theo cùng luật khung giờ danh mục: đủ hai đầu hoặc không có, hai đầu khác nhau, giờ bắt đầu lớn hơn giờ kết thúc là qua nửa đêm.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho Owner tạo món gồm: danh mục, tên, giá, trạm chế biến (bắt buộc); trạng thái (mặc định Đang bán), giá gốc, mô tả, nhãn, khung giờ bán (tùy chọn).
- **FR-002**: Hệ thống PHẢI cho Owner sửa từng phần món; trường không gửi giữ nguyên, kết quả được kiểm tra trên dữ liệu đã gộp.
- **FR-003**: Hệ thống PHẢI cho Owner xem một món chưa xóa theo mã.
- **FR-004**: Tên PHẢI dài 1–80 ký tự sau khi bỏ khoảng trắng đầu/cuối và không trùng (không phân biệt hoa thường) với món chưa xóa khác trong cùng danh mục.
- **FR-005**: Giá PHẢI là số nguyên ≥ 0, làm tròn tới bội số của 1.000 đ (bước là một giá trị tập trung một chỗ, mặc định 1.000); giá 0 hợp lệ.
- **FR-006**: Giá gốc, nếu có, được làm tròn cùng bước và PHẢI lớn hơn giá bán.
- **FR-007**: Mô tả, nếu có, PHẢI dài tối đa 300 ký tự; mô tả rỗng coi như không có.
- **FR-008**: Trạm PHẢI thuộc {Bếp, Bar, Quầy}; trạng thái thuộc {Đang bán, Tạm hết, Ẩn}; nhãn thuộc {Món mới, Bán chạy, Cay, Chay, Đặc biệt}, không lặp.
- **FR-009**: Danh mục của món PHẢI tồn tại và chưa xóa.
- **FR-010**: Lỗi dữ liệu PHẢI trả theo từng trường; lỗi không làm thay đổi dữ liệu.
- **FR-011**: Chỉ Owner được dùng API này; mọi thay đổi PHẢI được ghi nhật ký kiểm toán (trước/sau).
- **FR-012**: Món mới PHẢI nằm cuối danh mục của nó.

## Tiêu chí thành công

- **SC-001**: 100% bộ ca kiểm thử theo bảng 4.2 (tên, giá, giá gốc, mô tả, danh sách giá trị) cho kết quả đúng.
- **SC-002**: Không món nào được lưu với tên trùng trong danh mục, giá âm, giá không là bội số của 1.000, giá gốc ≤ giá bán, hoặc mô tả quá 300 ký tự.
- **SC-003**: Mỗi lần tạo/sửa thành công để lại đúng một bản ghi kiểm toán.

## Thực thể chính

- **Món ăn**: thuộc một danh mục; có tên, giá, giá gốc, mô tả, nhãn, trạm, trạng thái, khung giờ bán, thứ tự (đã có từ C-03).

## Giả định

- Chỉ Owner quản lý món menu chung ở giai đoạn này (nhất quán với danh mục C-01); Manager đề xuất món riêng chi nhánh thuộc hạng mục khác.
- Làm tròn nửa lên tới bội số gần nhất; chưa có màn cấu hình bước làm tròn.
- Ảnh chưa nằm trong hạng mục này.
- Giá sai kiểu (chuỗi, số thực) bị từ chối thay vì tự ép kiểu.

## Ngoài phạm vi

- Danh sách/lọc, xóa mềm qua API, đổi trạng thái nhanh (C-05); sắp xếp/nhân bản; ảnh; nhóm tùy chọn; lịch sử giá; ghi đè chi nhánh; phê duyệt món riêng chi nhánh; giao diện.
