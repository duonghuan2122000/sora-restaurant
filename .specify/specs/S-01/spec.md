# Spec S-01 — API lượt gọi chờ xác nhận + xác nhận
**Mã PBI**: S-01
**Hạng mục lộ trình**: S-01 (BE, 3h; phụ thuộc H-03, A-05)

- GET `/branches/{branch}/order-batches/pending`: lượt `pending` của phiên bàn đang mở, kèm món chờ, cũ nhất trước.
- POST `/branches/{branch}/order-batches/{id}/confirm`: lượt → `confirmed`, ghi `confirmed_by/at`; món `pending` → `cooking` (`confirmed_at`, `cooking_at`).
- Quyền: owner/manager/staff, đúng chi nhánh được giao (kitchen, chi nhánh khác → 403). Lượt không thuộc chi nhánh → 404; đã xác nhận → 409; phiên đã đóng → 409.
