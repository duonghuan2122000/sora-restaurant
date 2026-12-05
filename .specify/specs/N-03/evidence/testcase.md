# Test case N-03: Reverb tự host và queue worker

Môi trường: MariaDB 10.11 (DB `sora_restaurant`, test `sora_restaurant_test`), Rust 1.99, laravel-rust 0.1.6, Reverb `ws://127.0.0.1:8080`, API `http://127.0.0.1:8000`. Client: `ws-client.mjs` (Node 22, giao thức Pusher, kênh `spike.reverb`).

| Mã | Tương ứng | Đầu vào | Kết quả mong đợi | Kết quả thực tế | Trạng thái |
| --- | --- | --- | --- | --- | --- |
| TC-01 | T006, T009, FR-001 | Worker `--sleep=3` (mặc định), POST `/api/realtime/spike/queued` | Client nhận `BroadcastSpikeQueued` | Nhận sau ~3.0 s (`client-run1.log`) | PASS, nhưng chậm hơn SC-001 |
| TC-02 | T009, SC-001 | Worker `--sleep=1`, POST queued | Nhận trong dưới 2 s | Nhận sau ~0.29 s (`client-run2-sleep1.log`) | PASS |
| TC-03 | T010, kịch bản 2 | Worker tắt, POST queued, rồi bật worker | Job nằm trong `jobs`, được gửi sau khi bật worker | Job chờ (count=1), sau khi bật worker: count=0 và client nhận sự kiện (`client-run3-durable.log`) | PASS |
| TC-04 | T011, kịch bản 3 | Worker tắt, POST `immediate` | Client nhận ngay, không dùng queue | Nhận sau ~3 ms, `jobs` không tăng (`client-run4-immediate-worker-down.log`) | PASS |
| TC-05 | T008, T012 | `cargo test --test broadcast_spike` (fake broadcast) | 3 test pass | 3 passed (`cargo-test.log`) | PASS |
| TC-06 | T015 | `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` | Không lỗi | fmt OK, clippy không cảnh báo, test toàn bộ pass (trừ 2 test Garage `#[ignore]` đúng thiết kế) | PASS |

Ghi chú: không có ảnh chụp màn hình vì spike không có UI; bằng chứng là log và client WebSocket.
Lưu ý: trễ 3 s của TC-01 do khoảng chờ polling mặc định của worker; vì vậy lệnh chạy dev phải dùng `--sleep=1`.
