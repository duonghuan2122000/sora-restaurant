# Test case N-18

Kết quả chạy: `test-output.txt` (vitest; `npm run build` và `npm run lint` qua). Không chụp ảnh vì layout chưa có nội dung nghiệp vụ (chỉ trang tạm).

| Mã | Mô tả | Test | Kết quả |
|---|---|---|---|
| TC-01 | Gốc layout có class `dark` (ép nền tối) và hiển thị slot (FR-002/003) | `kds-layout.spec.ts` | Qua |
| TC-02 | `/kds` khớp 2 route (layout cha + trang con) (FR-001) | `kds-layout.spec.ts` | Qua |
| TC-03 | Route `/m`, `/admin`, `/`, spike, not-found không đổi | `router.spec.ts` | Qua |
