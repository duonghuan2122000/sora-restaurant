# Test case N-15

Kết quả chạy: `test-output.txt` (vitest: 4 file, 18 test qua; `npm run build` và `npm run lint` qua). Không chụp ảnh vì chưa có UI nghiệp vụ (chỉ trang tạm).

| Mã | Mô tả | Test | Kết quả |
|---|---|---|---|
| TC-01 | `/m`, `/admin`, `/kds` vào đúng route của bề mặt (FR-001/003) | `router.spec.ts` | Qua |
| TC-02 | `/`, `/spike/auth`, `/spike/echo` giữ nguyên (FR-004) | `router.spec.ts` | Qua |
| TC-03 | Đường dẫn lạ -> not-found (FR-005) | `router.spec.ts` | Qua |
| TC-04 | Mỗi file route chỉ chứa route dưới tiền tố của mình (FR-002) | `router.spec.ts` | Qua |
| TC-05 | Giá trị lưu lạ -> theo hệ thống; resolve sáng/tối (FR-006) | `theme.spec.ts` | Qua |
| TC-06 | Chọn chế độ được lưu và đặt class `dark`; system xóa giá trị lưu (FR-007) | `theme.spec.ts` | Qua |
