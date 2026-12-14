# Spec S-12: API sơ đồ bàn

**Mã PBI**: S-12
**Hạng mục lộ trình**: S-12 — BE, 2 giờ, phụ thuộc S-01, D-03

Nhân viên/Manager/Owner xem sơ đồ bàn của chi nhánh được giao: mỗi bàn có trạng thái, thời gian ngồi, tổng món.
- Trạng thái: `empty` (không có phiên mở), `occupied`, `pending_confirm` (có lượt chờ xác nhận), `calling` (có service_request pending). Ưu tiên calling > pending_confirm > occupied.
- Chỉ bàn `active`; nhóm theo khu vực (`areas.sort`).
- Quyền: SERVICE + đúng chi nhánh; bếp 403.
