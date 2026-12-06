# Kế hoạch F-03 (chế độ gọn, chỉ FE)

- `app/fe/src/stores/customerSession.ts`: store `scan(token)` (gọi `api`), lưu `sessionStorage`, bảng `scanErrorMessages`, `scanErrorMessage(e)`.
- `app/fe/src/views/customer/ScanView.vue`: gọi scan khi mount → `router.replace('customer-home')`; lỗi → `role=alert` + nút thử lại.
- `app/fe/src/router/customer.ts`: route con `t/:token` tên `customer-scan`.
- `app/fe/src/views/placeholder/CustomerHomeView.vue`: subtitle từ phiên thật thay dữ liệu mẫu.
- Rủi ro/BR: BR-15 (chỉ tin token); hợp đồng `.specify/specs/F-02/contracts/scan.md`.
- Kiểm thử: `src/__tests__/customer-scan.spec.ts` (mock `api`).
