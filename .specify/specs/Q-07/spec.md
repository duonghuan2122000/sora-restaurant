# Đặc tả tính năng: API đọc lịch sử giá của món

**Mã PBI**: Q-07
**Hạng mục lộ trình**: Q-07
**Ngày tạo**: 2026-12-25
**Trạng thái**: Nháp

## Mô tả tổng quan

Chủ quán/quản lý đang xem danh sách món trên trang quản trị cần xem lại lịch sử đổi giá của một món (chung hoặc riêng chi nhánh): mỗi lần giá đổi, ai đổi, giá cũ → mới, lúc nào. Màn hình đọc lịch sử giá (Q-02) đã làm xong ở phía giao diện nhưng gọi vào một API chưa tồn tại; tính năng này bổ sung đúng API đó để màn hình chạy được thật.

## Kịch bản & luồng người dùng

### Luồng chính

Owner hoặc Manager mở danh sách món trên trang quản trị, bấm xem lịch sử giá của một món → hệ thống trả về danh sách các lần đổi giá của món đó (cả giá chung lẫn giá riêng từng chi nhánh), mới nhất hiển thị trước, kèm thời điểm, người sửa, giá cũ, giá mới.

### Kịch bản chấp nhận

1. Món đã từng đổi giá chung và/hoặc giá riêng ở một hay nhiều chi nhánh → trả về đủ các lần đổi, sắp mới nhất trước, mỗi dòng phân biệt được là đổi giá chung hay giá riêng của chi nhánh nào.
2. Món chưa từng đổi giá (giá hiện tại là giá lúc tạo) → trả về danh sách rỗng, không lỗi.
3. Món không tồn tại hoặc đã xóa → báo lỗi không tìm thấy, không trả dữ liệu của món khác.
4. Người xem không có quyền quản trị (chưa đăng nhập, hoặc là khách/bếp) → bị từ chối, không thấy dữ liệu giá.
5. Manager chỉ được giao một số chi nhánh nhất định vẫn xem được đầy đủ lịch sử giá của món (kể cả các lần đổi giá riêng ở chi nhánh không thuộc mình) — vì đây là lịch sử của món trên toàn hệ thống, không phải dữ liệu riêng một chi nhánh.

### Trường hợp biên

- Món có rất nhiều lần đổi giá (nhiều năm sử dụng) vẫn trả đủ, không giới hạn trang ở MVP này (danh sách món của một quán nhỏ không đến mức cần phân trang ngay).
- Nhiều lần đổi giá xảy ra cùng một giây (ví dụ sửa giá hàng loạt) vẫn giữ đúng thứ tự thời gian xảy ra trước/sau.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho Owner và Manager xem được toàn bộ lịch sử đổi giá (chung và riêng chi nhánh) của một món, không giới hạn theo chi nhánh được giao.
- **FR-002**: Mỗi lần đổi giá trả về PHẢI có: thời điểm đổi, người đổi, giá cũ, giá mới, và phân biệt được là giá chung hay giá riêng của chi nhánh nào.
- **FR-003**: Danh sách PHẢI được sắp xếp theo thời điểm đổi giá, mới nhất trước.
- **FR-004**: Hệ thống PHẢI từ chối truy cập với người dùng không phải Owner/Manager (khách, bếp, nhân viên, chưa đăng nhập).
- **FR-005**: Hệ thống PHẢI báo lỗi rõ ràng khi món không tồn tại, không trả nhầm dữ liệu món khác.
- **FR-006**: Món chưa từng đổi giá PHẢI trả về danh sách rỗng, không báo lỗi.

## Tiêu chí thành công

- **SC-001**: Màn hình lịch sử giá đã có (Q-02) hiển thị đúng dữ liệu thật khi mở với một món đã từng đổi giá, không còn báo lỗi "không gọi được".
- **SC-002**: Thứ tự hiển thị luôn mới nhất trước, đúng 100% với thời điểm đổi giá thực tế.
- **SC-003**: Người không có quyền quản trị không xem được lịch sử giá của bất kỳ món nào.

## Giả định

- Hợp đồng dữ liệu (tên trường, đường dẫn) giữ nguyên như phía giao diện đã chốt ở Q-02 để không phải sửa lại màn hình đó: `GET /menu-items/{id}/price-history` trả `{"items": [{"id", "branch_id", "branch_name", "old_price", "new_price", "changed_by", "changed_at"}]}`, `branch_id = null` nghĩa là lần đổi giá chung.
- Dữ liệu nguồn là bảng lịch sử giá đã có sẵn từ hạng mục nền tảng (Q-01); hạng mục này chỉ đọc, không ghi thêm dữ liệu mới.
- `changed_by` trả về dạng hiển thị được ngay (tên người sửa), không cần giao diện tra cứu thêm.
- Không giới hạn số lượng/paging ở bản này (quy mô dữ liệu một quán nhỏ).

## Ngoài phạm vi

- Lọc theo khoảng thời gian hoặc theo chi nhánh cụ thể trên API này (có thể bổ sung sau nếu cần).
- Hiển thị lịch sử giá gộp nhiều món cùng lúc (báo cáo).
- Sửa cách ghi lịch sử giá (thuộc Q-01, đã xong, không đổi lại).
