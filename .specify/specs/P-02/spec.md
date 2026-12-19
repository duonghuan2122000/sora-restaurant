# Đặc tả tính năng: Món riêng chi nhánh — tạo, sửa, gửi duyệt

**Mã PBI**: P-02
**Hạng mục lộ trình**: P-02
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng

## Mô tả tổng quan

Manager đề xuất món chỉ bán tại chi nhánh mình: tạo ở trạng thái Nháp, sửa, rồi gửi Owner duyệt (nghiệp vụ mục 4.7).

## Kịch bản & luồng người dùng

1. Manager tạo món riêng cho chi nhánh được giao → món ở trạng thái Nháp.
2. Manager sửa món Nháp hoặc bị Từ chối.
3. Manager gửi duyệt → Chờ duyệt, ghi nhận một lần gửi duyệt.

### Trường hợp biên
- Món đang Chờ duyệt hoặc Đã duyệt: không sửa, không gửi lại.
- Manager chi nhánh khác: bị từ chối; không xem/sửa được món không thuộc chi nhánh.
- Danh mục bị xóa trước khi gửi: không gửi được.

## Yêu cầu chức năng

- **FR-001**: Owner và Manager chi nhánh được giao PHẢI tạo được món riêng (Nháp), cùng luật dữ liệu như món chung, trong danh mục của menu chung.
- **FR-002**: PHẢI xem được danh sách món riêng của chi nhánh kèm trạng thái duyệt và lý do từ chối.
- **FR-003**: PHẢI sửa được món Nháp/Từ chối; trạng thái khác bị từ chối (409).
- **FR-004**: PHẢI gửi duyệt được món Nháp/Từ chối → Chờ duyệt, lưu bản đề xuất.
- **FR-005**: Món chưa Đã duyệt PHẢI không xuất hiện ở menu khách, không gọi được, không vào báo cáo; món riêng không bao giờ hiện ở chi nhánh khác.
- **FR-006**: Tạo/sửa/gửi duyệt PHẢI ghi nhật ký.

## Tiêu chí thành công

- **SC-001**: 0 món chưa duyệt lộ ra cho khách; 0 món riêng hiện ở chi nhánh khác.

## Giả định (tự quyết, không có người dùng)

- Owner cũng được gọi các thao tác này (Owner toàn quyền).
- Sửa món Từ chối giữ trạng thái Từ chối (còn thấy lý do) tới khi gửi lại.
- Chặn sửa khi Chờ duyệt để Owner duyệt đúng bản đã gửi.
- Trùng tên: món riêng không được trùng món chung hoặc món riêng cùng chi nhánh trong danh mục; món riêng không chặn Owner đặt tên món chung.
- Danh mục chỉ có món riêng vẫn không xóa được (giữ hành vi hiện có).

## Ngoài phạm vi

Owner duyệt/từ chối (P-04), giao diện (P-03, P-05), sửa món đã duyệt (P-07), thông báo (P-08), xóa món riêng.
