# Wiki note F-03
- Đã làm: FE khởi tạo phiên khách từ QR + trang lỗi thân thiện.
- File chính: app/fe/src/stores/customerSession.ts, views/customer/ScanView.vue, router/customer.ts, CustomerHomeView.vue (subtitle thật).
- Quyết định: đường dẫn QR `/m/t/:token`; phiên lưu `sessionStorage` khóa `sora-customer-session`; 3 mã lỗi F-02 → thông báo riêng, `network_error` có thử lại.
- Test: app/fe/src/__tests__/customer-scan.spec.ts; log ở .specify/specs/F-03/evidence/.
- Wiki nên cập nhật: trang FE khách (cong-nghe), lộ trình (F-03 xong), QR dùng URL `/m/t/:token` (BE/D-xx sinh URL này).
