# S-15 — Thêm món hộ khách (wiki-note)

**Đã làm**: nhân viên (Owner/Manager/Staff đúng chi nhánh) thêm món vào phiên đang mở thay khách; lượt gọi lưu `source = staff`; FE dùng lại menu + giỏ của màn khách.

**API**: `POST /branches/{branch}/sessions/{id}/orders` (nhóm SERVICE + `require_branch`), body giống H-03 `{idempotency_key, note?, lines:[{item_id, qty, option_ids?, seen_price?, note?}]}` → 201 `{id, status, replayed:false}` hoặc 200 `{id, status, replayed:true}` khi trùng khóa.
- 404 phiên không thuộc chi nhánh; 409 `session_closed`; 403 sai chi nhánh hoặc vai trò bếp; 422 `invalid_line_count` hoặc `errors.line_i` như khách (BR-01/02/08/17).

**Quyết định**: tách helper dùng chung `create_batch` + `finish_create` với H-03, `staff_create` chỉ kiểm phiên/chi nhánh + truyền `source = "staff"`; không rate limit và không chặn `ordering_enabled` (cờ dành cho khách tự gọi), vẫn áp dụng `auto_confirm`. Khóa idempotency dùng chung toàn cục như H-03.

**Code BE**: `app/be/src/http/handlers/orders.rs` (`create_batch`, `finish_create`, `staff_create`), `app/be/src/routes/web.rs`, test `app/be/tests/staff_order.rs` (5 test).
**Code FE**: `app/fe/src/lib/tableOrders.ts` (`submitStaffOrder`), màn `app/fe/src/views/admin/SessionOrderView.vue` (route `/admin/sessions/:id/order` tên `admin-session-order`) dùng lại `fetchBranchMenu` (E-11/D-09), `CategoryBar`, `MenuItemList`, `ItemDetailSheet`, `useCartStore`, `parseLineIssues`; nút "Thêm món" (`data-testid=add-items`) trên bàn có phiên ở `app/fe/src/views/admin/TableMapView.vue`; test `app/fe/src/__tests__/session-order.spec.ts`, cập nhật `__tests__/table-move.spec.ts`.

**Giả định**: menu hiệu lực E-11 hiện chưa có biến thể/topping nên màn dùng nguyên menu đó; giỏ là `sora-cart` dùng chung với màn khách, xóa sau khi gửi thành công.

**Wiki nên cập nhật**: trang nghiệp vụ đơn/phục vụ (thêm món hộ khách, `source=staff`), trang công nghệ FE (màn thêm món hộ khách + route), lộ trình S-15 ✅.
