# Kế hoạch: R-02

- `app/fe/src/lib/revenue.ts` (mới): kiểu `RevenueReport`, `fetchRevenue`, `defaultRange()` (7 ngày tính cả hôm nay theo UTC+7), `validateRange` (from <= to, <= 92 ngày).
- `app/fe/src/views/admin/RevenueView.vue` (mới): 2 ô ngày, thẻ tổng, bảng ngày; theo mẫu `TableListView`.
- `app/fe/src/router/admin.ts`: route `reports` (`managementOnly`). `admin-nav.ts` đã có mục "Báo cáo" `/admin/reports`.
- `app/fe/src/__tests__/revenue.spec.ts`, `revenue-view.spec.ts` (mới).
- Rủi ro: ngày VN tính tay từ UTC+7 để không lệch theo múi giờ trình duyệt; tiền là số nguyên.
