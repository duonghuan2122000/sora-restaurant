# Đặc tả tính năng: Owner duyệt / từ chối món riêng

**Mã PBI**: P-04
**Hạng mục lộ trình**: P-04
**Ngày tạo**: 2026-12-20
**Trạng thái**: Sẵn sàng

## Mô tả tổng quan

Chủ chuỗi (Owner) quyết định món riêng đang Chờ duyệt của chi nhánh: duyệt (món lên menu chi nhánh đó) hoặc từ chối kèm lý do bắt buộc (Manager sửa rồi gửi lại). Căn cứ mục 4.7 docs/nghiep-vu.md.

## Kịch bản chấp nhận

1. Món Chờ duyệt, Owner duyệt: món thành Đã duyệt, khách của đúng chi nhánh đó thấy ngay.
2. Món Chờ duyệt, Owner từ chối có lý do: món thành Từ chối, Manager thấy lý do, sửa và gửi lại được.
3. Từ chối thiếu lý do / lý do trống / dài hơn 500 ký tự: bị báo lỗi, món giữ nguyên.
4. Người không phải Owner: bị từ chối quyền. Món không ở trạng thái Chờ duyệt: báo xung đột. Món không thuộc chi nhánh: không tìm thấy.

## Yêu cầu chức năng

- **FR-001**: Chỉ Owner được duyệt hoặc từ chối.
- **FR-002**: Chỉ quyết định được món Chờ duyệt.
- **FR-003**: Từ chối PHẢI có lý do (1–500 ký tự sau khi bỏ khoảng trắng).
- **FR-004**: Quyết định được lưu vào lần gửi duyệt mới nhất (kết quả, người quyết, thời điểm, lý do).
- **FR-005**: Mỗi quyết định PHẢI ghi nhật ký (ai, chi nhánh, lúc nào, giá trị cũ và mới).
- **FR-006**: Khi duyệt, kiểm lại luật của món (ví dụ tên vừa trùng món chung mới); vi phạm thì không duyệt.

## Tiêu chí thành công

- **SC-001**: 100% quyết định có bản ghi nhật ký và người quyết.
- **SC-002**: Món được duyệt hiện cho khách ngay ở lần xem menu kế tiếp.

## Giả định

- Độ dài lý do tối đa 500 ký tự (theo lý do hủy món).

## Ngoài phạm vi

- Danh sách hàng chờ toàn chuỗi (P-05), duyệt bản sửa món đã duyệt (P-07), thông báo (P-08).
