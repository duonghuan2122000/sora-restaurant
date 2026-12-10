# Wiki note: R-05 — Màn top món (FE)

- **Đã làm**: màn `/admin/reports/top-items` (owner/manager) gọi API R-04; lọc ngày, danh mục, khung giờ, sắp xếp best/worst, tiêu chí qty/revenue.
- **File code chính**: `app/fe/src/lib/topItems.ts`, `app/fe/src/views/admin/TopItemsView.vue`, `router/admin.ts`, `lib/admin-nav.ts`, tests `top-items*.spec.ts`.
- **Quyết định**: không tải được danh mục thì ẩn bộ lọc; khung giờ sai chặn ở FE.
- **Wiki nên cập nhật**: trang báo cáo trong `wiki/nghiep-vu/`, trang FE trong `wiki/cong-nghe/`, trạng thái R-05 ở `wiki/lo-trinh/`.
