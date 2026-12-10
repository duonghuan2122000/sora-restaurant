# Wiki note: R-02 Màn doanh thu theo ngày

- Đã làm: màn `/admin/reports` (FE) dùng API R-01. Chọn khoảng ngày (mặc định 7 ngày VN), thẻ tổng và bảng từng ngày.
- File chính: `app/fe/src/lib/revenue.ts` (`fetchRevenue`, `defaultRange`, `validateRange`), `app/fe/src/views/admin/RevenueView.vue`, route `reports` (`managementOnly`) trong `app/fe/src/router/admin.ts`.
- Quy tắc: chi nhánh lấy từ `auth.currentBranch`; ngày VN tính từ UTC+7 không phụ thuộc múi giờ trình duyệt; giới hạn 92 ngày kiểm tra ở client trước khi gọi.
- Test: `revenue.spec.ts`, `revenue-view.spec.ts`; sửa `admin-layout.spec.ts` (mục mờ 3 → 2). Log: `evidence/fe-test.log` (đã dọn).
- Wiki nên cập nhật: `wiki/nghiep-vu/bao-cao`, `app/fe/CLAUDE.md` (thêm mục "Màn doanh thu (R-02)"), `docs/lo-trinh.md` (✅ R-02 và checklist).
