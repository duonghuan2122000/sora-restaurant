# Đặc tả: E-11

**Mã PBI**: E-11
**Hạng mục lộ trình**: E-11

Endpoint menu khách (BE): `GET /api/customer/sessions/{token}/menu`. Chi nhánh suy ra từ token phiên (BR-15), phiên phải `open` (404 `invalid_session_token`, 409 `session_closed`). Trả `{categories:[{id,name,items:[{id,category_id,name,price,compare_price,station,sold_out}]}]}` dựng từ menu hiệu lực E-10 (hợp đồng `menu.ts` của FE bám theo JSON này). Cache theo chi nhánh; mọi ghi thành công vào menu chung / ghi đè / giá riêng / hết món xóa cache.

Ngoài phạm vi: khung giờ bán, tùy chọn món, ảnh/mô tả, kiểu `menu.ts` ở FE.
