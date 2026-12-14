# Spec S-17: UI chuyển bàn

**Mã PBI**: S-17
**Hạng mục lộ trình**: S-17
Phạm vi FE, 2 giờ. Phụ thuộc S-13 (✅), S-16 (hđ, BE làm song song).

## Yêu cầu
- Trên màn `/admin/table-map`, bàn có phiên (status khác `empty`) có nút "Chuyển bàn".
- Bấm nút → chọn bàn đích; chỉ liệt kê bàn `status === 'empty'` (mọi khu vực, cùng chi nhánh).
- Xác nhận → gọi API chuyển bàn; thành công thì tải lại sơ đồ; lỗi 409/422 hiện thông báo, giữ hộp chọn.
- Không có bàn trống → báo "Không còn bàn trống."

## Ngoài phạm vi
Realtime (RT-07), phân quyền ngoài quyền sẵn có của màn.

## Hợp đồng giả định (S-16 chưa có)
`POST /branches/{b}/sessions/{id}/move` body `{table_id}`; 409/422 khi bàn đích không trống.
