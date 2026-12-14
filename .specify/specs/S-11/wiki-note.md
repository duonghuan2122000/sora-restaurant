# S-11 wiki-note
Đã làm: màn "Chờ bưng" (`/admin/ready`) liệt kê món ready, nút "Đã bưng".
File chính: app/fe/src/lib/readyItems.ts, views/admin/ReadyItemsView.vue, __tests__/ready-items.spec.ts.
Quyết định: BE S-10 chưa có → hợp đồng giả định (GET /branches/{b}/order-items/ready, POST .../{id}/serve, 409 item_not_ready); cần đối chiếu khi S-10 xong.
Wiki nên cập nhật: trang FE màn nhân viên / lộ trình M2.
