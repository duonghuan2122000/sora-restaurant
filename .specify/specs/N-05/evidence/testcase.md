# Test case N-05: Ủy quyền kênh private qua POST /broadcasting/auth

Môi trường: MariaDB 10.11, Rust 1.99, laravel-rust 0.1.6, Reverb `ws://127.0.0.1:8080`, API `http://localhost:8000`, session driver mặc định; người dùng thử `spike@sora.test`. Client thật: `laravel-echo` + `pusher-js` chạy bằng Node (`echo-private-check.mjs`) thay cho trình duyệt vì môi trường agent không có GUI (như N-04); logic xin quyền trùng `channelAuthorizer` ở `app/fe/src/lib/echo.ts`.

| Mã | Tương ứng | Đầu vào | Mong đợi | Thực tế | Trạng thái |
| --- | --- | --- | --- | --- | --- |
| TC-01 | T004/T005, FR-001, KB1 | `cargo test --test broadcast_auth`: đăng nhập rồi POST `/broadcasting/auth` kênh `private-spike.private` | 200 | 200 | PASS |
| TC-02 | FR-002, KB2 | Cùng test, không cookie | 403 | 403 | PASS |
| TC-03 | KB3 | Đăng nhập → đăng xuất → xin quyền | 403 | 403 | PASS |
| TC-04 | FR-003, KB4 | Đăng nhập, kênh `private-spike.denied` | 403 | 403 | PASS |
| TC-05 | Biên | Kênh chưa đăng ký `private-spike.unknown` | 403 | 403 | PASS |
| TC-06 | FR-005 | Sự kiện `BroadcastSpikePrivate` | phát lên `private-spike.private` | đúng kênh, payload `message=private` | PASS |
| TC-07 | FR-001/FR-004/SC-001, KB1 | `node echo-private-check.mjs login` (Reverb + API thật) | `spike.private` allowed, `spike.denied` denied, nhận sự kiện < 2 s | allowed/denied đúng, nhận sau **23 ms** — `echo-private-login.log` | PASS |
| TC-08 | FR-002/SC-002, KB2 | `node echo-private-check.mjs guest` | cả hai denied, không nhận sự kiện | AUTH 403 cả hai, `received=false` — `echo-private-guest.log` | PASS |
| TC-09 | Biên CSRF | `node csrf-check.mjs`: đã đăng nhập, thiếu / có `X-XSRF-TOKEN` | 419 / 200 | 419 / 200 — `csrf-check.log` | PASS |
| TC-10 | T008 | `npm run test:unit`: `channelAuthorizer` gửi cookie + header, 403 → lỗi | pass | 8 test pass (3 file) — `fe-checks.log` | PASS |
| TC-11 | T009 | `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test`; `npm run build`, `lint` | không lỗi | tất cả qua — `cargo-test.log`, `fe-checks.log` | PASS |

## Ghi chú

- Không có ảnh chụp màn hình trình duyệt (không có GUI); bằng chứng thay thế là log các script Node dùng đúng thư viện sản phẩm.
- Phát hiện: kết nối broadcast `discard` mặc định trong test luôn khiến `/broadcasting/auth` trả 403 (không ký được) — test ủy quyền phải dùng app cấu hình `BROADCAST_CONNECTION=reverb` + khóa giả. Test client luôn gắn same-origin nên không kiểm được 419 trong `cargo test`; kiểm bằng HTTP thật (TC-09).
- Chưa kiểm: trang `PrivateEchoSpikeView.vue` trong trình duyệt thật, hết hạn phiên giữa chừng.
- Toolchain: máy agent thiếu component `cargo` của Rust 1.99 và MySQL — đã cài lại toolchain và MariaDB cục bộ để chạy test (không đổi code).
