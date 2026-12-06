# Đặc tả: Nút tạm đóng + trang QR "tạm nghỉ" cho khách

**Mã PBI**: B-09
**Hạng mục lộ trình**: B-09
**Phạm vi**: FE, 2 giờ; phụ thuộc B-08 (API pause/reopen), F-03 (quét QR ở FE)

## Kịch bản
1. Owner thấy nút "Tạm đóng" ở chi nhánh `active`, "Mở lại" ở chi nhánh `paused`; Manager/Staff không thấy; chi nhánh `closed` không có nút.
2. Bấm "Tạm đóng" → xác nhận → gọi `POST /branches/{id}/pause`; thành công thì tải lại danh sách.
3. Lỗi 409 (BR-16 còn phiên mở, sai trạng thái) → hiện nguyên thông báo của máy chủ.
4. Khách quét QR của chi nhánh tạm đóng (`branch_unavailable`) → trang "Quán đang tạm nghỉ" kèm nút thử lại.

## Yêu cầu
- FR-001..004 tương ứng bốn kịch bản trên. Nhãn trạng thái `paused` = "Tạm đóng" (trước đây sai khóa `closed`).
- Ngoài phạm vi: sửa BE, ẩn nút theo giờ, đóng vĩnh viễn.
