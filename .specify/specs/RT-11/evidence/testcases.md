# RT-11: test case

| Task | Input | Expected / Actual | Kết quả |
|------|-------|-------------------|---------|
| T001-T003 gọi nhân viên | Gửi `call_staff` rồi gửi trùng | Phát đúng 1 `ServiceRequestCreated` trên `private-branch.{id}.service` | PASS |
| T001-T003 món sẵn sàng | Sẵn sàng, bấm lại (409), Hoàn tác | Phát 1 lần, 409 không phát, hoàn tác phát lần 2 | PASS |
| T004-T005 màn Yêu cầu / Chờ bưng / Sơ đồ bàn | Bắn sự kiện giả | Tải lại danh sách, bàn chuyển sang "Gọi nhân viên" | PASS |
| E2E Yêu cầu (Reverb thật) | Khách gọi qua API | Sau 2 giây có 1 yêu cầu (`result.png`); màn này còn thăm dò 10 giây | PASS |
| E2E Chờ bưng (Reverb thật, không thăm dò) | Bếp bấm Sẵn sàng rồi Hoàn tác | Danh sách 0 → 1 → 0 không tải lại trang | PASS |

Ghi chú E2E: phải gán trạm `kitchen` cho tài khoản bếp mẫu và đặt món sang `cooking` trực tiếp trong DB (xem "Phát hiện" trong wiki-note). Âm thanh chưa nghe thử trên thiết bị thật.

## Tổng kết

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`: qua.
- `cargo test`: 424 passed, 0 failed.
- FE `npm run build` qua; `vitest`: 87 file, 536 test passed; `npm run lint` qua.
