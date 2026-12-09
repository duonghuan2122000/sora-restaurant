# Spec: E-14 — Tránh ghi audit trùng khi "trở về giá chung" chạy đồng thời

**Mã PBI**: E-14
**Hạng mục lộ trình**: E-14

BE, 1 giờ, phụ thuộc E-03. DELETE /branches/{branch}/item-prices/{item} chỉ ghi audit_logs/price_history khi request thực sự đổi giá riêng về NULL; 2 request đồng thời chỉ sinh 1 dòng audit.
