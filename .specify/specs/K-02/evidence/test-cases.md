# Test case K-02

Kết quả: eslint sạch, `vue-tsc --noEmit -p tsconfig.vitest.json` sạch, vitest 73 file / 431 test qua. Không chụp ảnh (không có BE chạy).

| Mã | Mô tả | Test | Kết quả |
|---|---|---|---|
| TC-01 | Gom món theo batch_id, giữ thứ tự | `kds-board.spec.ts` | Qua |
| TC-02 | Phút chờ làm tròn xuống, không âm | `kds-board.spec.ts` | Qua |
| TC-03 | Thẻ hiện bàn, giờ chờ, ghi chú lượt/món | `kds-board.spec.ts` | Qua |
| TC-04 | Rỗng, lỗi, manager chọn trạm và tải lại | `kds-board.spec.ts` | Qua |
