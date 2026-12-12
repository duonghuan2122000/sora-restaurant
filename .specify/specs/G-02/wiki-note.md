# Wiki note — G-02: Nút gọi nhân viên trên trang khách

**Đã làm**: Nút "Gọi nhân viên" ở thanh dưới trang khách mở sheet với 3 lựa chọn (Gọi phục vụ, Xin thêm
đá/khăn/chén, Khác + ghi chú ≤500) gọi `POST /api/customer/sessions/{token}/service-requests` (G-01).

**File chính**: `app/fe/src/lib/serviceRequests.ts`, `app/fe/src/components/customer/CallStaffSheet.vue`,
`app/fe/src/views/placeholder/CustomerHomeView.vue`, `app/fe/src/__tests__/call-staff.spec.ts` (4 test).

**Quyết định**: chế độ gọn (không spec/plan/tasks riêng, hạng mục 1 làn FE). Thông báo lỗi tiếng Việt map theo
mã G-01 (duplicate_request, request_cooldown, too_many_requests, session_closed, invalid_session_token).
Chống trùng/spam do BE; FE chỉ khóa nút khi đang gửi. Chưa có trạng thái "đã gọi" bền vững sau khi đóng sheet.

**Wiki nên cập nhật**: trang nghiệp vụ gọi nhân viên, trang FE khách.
