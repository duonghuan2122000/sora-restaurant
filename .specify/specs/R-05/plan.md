# Kế hoạch R-05 (chế độ gọn, chỉ FE)
- `app/fe/src/lib/topItems.ts`: kiểu, `fetchTopItems`, `validateHours` (dùng lại `validateRange`, `defaultRange` của revenue.ts).
- `app/fe/src/views/admin/TopItemsView.vue`: bộ lọc + bảng, theo mẫu RevenueView.
- `router/admin.ts`: route `reports/top-items`; `lib/admin-nav.ts`: mục "Top món".
- Test: `src/__tests__/top-items-view.spec.ts`, `top-items.spec.ts`.
- Rủi ro: không đổi nghiệp vụ; khung giờ sai phải chặn trước khi gọi (BE trả 422).
