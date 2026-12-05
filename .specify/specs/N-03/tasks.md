# Danh sách Task: Spike Reverb tự host và queue worker

**Mã PBI**: N-03
**Nguồn**: plan.md, spec.md, research.md, quickstart.md

Spec không có mức ưu tiên P1/P2; hai nhóm kịch bản chấp nhận được ánh xạ thành:
- **US1** (P1): phát một sự kiện thử từ API tới client WebSocket qua Reverb (kịch bản 1 và 4).
- **US2** (P2): độ bền khi worker tắt và đường `immediately` (kịch bản 2 và 3).

## Pha 1: Setup

- [X] T001 Xác nhận `app/be/.env` có `QUEUE_CONNECTION=database`, `BROADCAST_CONNECTION=reverb`, `REVERB_APP_SECRET` không rỗng (dựa trên `app/be/.env.example`)
- [X] T002 [P] Chạy migration tạo bảng queue và ghi lệnh chính xác vào `.specify/specs/N-03/quickstart.md`

## Pha 2: Foundational

- [X] T003 Xác định lệnh chính xác của laravel-rust 0.1.6 để chạy queue worker và Reverb, ghi vào `.specify/specs/N-03/research.md`
- [X] T004 Tạo lớp sự kiện thử phát qua broadcasting tại `app/be/src/` (tên rõ ràng, ví dụ `BroadcastSpikeEvent`, kênh thử)
- [X] T005 Thêm route hoặc lệnh thử kích hoạt phát sự kiện tại `app/be/src/routes/` (không đụng `app/be/src/routes/channels.rs`)

## Pha 3: User Story 1 - Đường đi đầu-cuối (Ưu tiên: P1)

**Mục tiêu**: một sự kiện thử từ API đến được client WebSocket.
**Tiêu chí kiểm thử độc lập**: client đăng ký kênh thử nhận được sự kiện trong dưới 2 giây (SC-001).

- [X] T006 [US1] Chạy Reverb (`reverb:start`) và queue worker ở hai tiến trình riêng, ghi log vào `.specify/specs/N-03/evidence/`
- [X] T007 [US1] Viết client WebSocket kiểm thử (script nhỏ, không đưa vào app) tại `.specify/specs/N-03/evidence/client.js` hoặc tương đương
- [X] T008 [US1] Viết bài thử tích hợp `#[ignore]` tại `app/be/tests/broadcast_spike.rs` phát sự kiện và kiểm tra hàng đợi có ghi job
- [X] T009 [US1] Chạy kịch bản 1, ghi kết quả đo độ trễ vào `.specify/specs/N-03/evidence/`

## Pha 4: User Story 2 - Độ bền và đường `immediately` (Ưu tiên: P2)

**Mục tiêu**: sự kiện không mất khi worker tắt; `immediately` không phụ thuộc worker.
**Tiêu chí kiểm thử độc lập**: kịch bản 2 và 3 trong spec.md đều đạt.

- [X] T010 [US2] Tắt worker, phát sự kiện không `immediately`, bật lại worker và kiểm tra sự kiện được gửi, ghi vào `.specify/specs/N-03/evidence/`
- [X] T011 [US2] Phát sự kiện với `immediately` khi worker tắt và kiểm tra client vẫn nhận, ghi vào `.specify/specs/N-03/evidence/`
- [X] T012 [US2] Thêm trường hợp kiểm thử tương ứng vào `app/be/tests/broadcast_spike.rs`

## Pha cuối: Polish & Cross-cutting

- [X] T013 Cập nhật `docs/yeu-cau-phi-chuc-nang.md` mục 7: chốt driver queue, ghi cách chạy Reverb, đánh dấu điểm đã giải quyết
- [X] T014 Cập nhật `docs/yeu-cau-phi-chuc-nang.md` mục 1.4 nếu lệnh hoặc biến môi trường thực tế khác với mô tả
- [X] T015 Chạy `cargo test` cho BE và xác nhận bài thử mới không làm hỏng các test hiện có

## Sơ đồ phụ thuộc

- Setup (T001–T002) → Foundational (T003–T005) → US1 (T006–T009) → US2 (T010–T012) → Polish (T013–T015)
- US2 cần US1 vì dùng cùng đường phát sự kiện và client kiểm thử.

## Cơ hội song song

- T001 và T002 có thể chạy song song.
- Trong US1, T007 và T008 có thể làm song song sau khi T006 xong.

## Chiến lược triển khai

- MVP đề xuất: US1 (chứng minh đường đi đầu-cuối và chốt cách chạy).
- Sau đó US2 để kiểm chứng độ bền và chốt driver queue.
