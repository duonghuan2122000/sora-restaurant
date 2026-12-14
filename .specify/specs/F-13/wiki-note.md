# wiki-note F-13
- Đã làm: khóa gọi món khi chi nhánh đóng cửa (BR-07) và khi món ngoài khung giờ (BR-08) ở menu khách.
- Code chính: app/fe/src/lib/customerMenu.ts (`available_now`, `sale_from`, `isOrderable`), components/customer/MenuItemCard.vue, MenuItemList.vue, views/placeholder/CustomerHomeView.vue.
- Quyết định: dữ liệu vẫn giả đến khi nối E-11; `available_now`/`sale_from` là hợp đồng đề xuất cho API menu; server vẫn phải kiểm tra lại khi gửi đơn.
- Wiki nên cập nhật: trang prototype/menu khách, lộ trình F-13 ✅.
