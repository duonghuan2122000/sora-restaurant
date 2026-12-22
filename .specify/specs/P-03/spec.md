# Đặc tả tính năng: Màn món riêng của chi nhánh (Manager)

**Mã PBI**: P-03
**Hạng mục lộ trình**: P-03
**Ngày tạo**: 2026-12-22
**Trạng thái**: Sẵn sàng

## Mô tả tổng quan
Manager (và Owner) xem, tạo, sửa món riêng của chi nhánh đang chọn và gửi Owner duyệt; thấy trạng thái và lý do từ chối (nghiệp vụ mục 4.7).

## Kịch bản chấp nhận
1. Mở `/admin/menu/own-items` → danh sách món riêng kèm trạng thái Nháp / Chờ duyệt / Đã duyệt / Từ chối.
2. Thêm món → lưu thành Nháp.
3. Món Nháp: Sửa hoặc Gửi duyệt → Chờ duyệt.
4. Món Từ chối: hiện lý do; Sửa rồi Gửi lại.
5. Món Chờ duyệt / Đã duyệt: chỉ xem.
6. Owner chưa chọn chi nhánh: nhắc chọn, không gọi API.

## Yêu cầu chức năng
- **FR-001**: PHẢI dùng API P-02 `/branches/{branch}/own-items`.
- **FR-002**: Manager PHẢI đọc được danh mục menu chung (chỉ đọc) để chọn danh mục cho món.
- **FR-003**: Lỗi 422 hiện đúng chỗ; 409 (trạng thái đã đổi) thì tải lại danh sách.

## Tiêu chí thành công
- **SC-001**: Hiện trạng thái và lý do từ chối.

## Ngoài phạm vi
- Sửa món đã duyệt (P-07), xóa món riêng (chưa có API), thông báo (P-08), menu khách (P-06), gắn nhóm tùy chọn.
