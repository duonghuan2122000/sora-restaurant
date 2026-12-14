# S-11 — Màn "Chờ bưng"
**Mã PBI**: S-11
**Hạng mục lộ trình**: S-11
Phạm vi FE, 2 giờ. Phụ thuộc S-10 (hợp đồng API; BE chưa có → bám hợp đồng giả định ở `lib/readyItems.ts`).
- Route `/admin/ready`: danh sách món `ready` của chi nhánh hiện tại (bàn, món, số lượng, ghi chú).
- Nút "Đã bưng" → POST serve, món biến khỏi danh sách; 409 → báo lỗi + tải lại.
- Không đụng `/admin/orders`, `/admin/table-sessions`. Realtime thuộc RT-*, ngoài phạm vi.
