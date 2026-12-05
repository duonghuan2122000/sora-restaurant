# Kế hoạch triển khai: Spike Reverb tự host và queue worker

**Mã PBI**: N-03
**Liên kết spec**: .specify/specs/N-03/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: Rust (rust-version 1.99), Laravel for Rust 0.1.6 với feature `reverb`.
- Hàng đợi: `QUEUE_CONNECTION=database` (đề xuất), phương án Redis giữ làm dự phòng.
- Broadcasting: `BROADCAST_CONNECTION=reverb`, `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME`.
- Lưu trữ dữ liệu: MySQL (bảng queue khi dùng driver `database`).
- Kiểm thử: bài thử tích hợp có điều kiện (chạy khi có Reverb và queue worker), cùng bằng chứng thủ công.
- Nền tảng triển khai: local/dev trước; production ghi hướng dẫn, chưa triển khai.
- Ràng buộc hiệu năng: sự kiện đến client trong dưới 2 giây (SC-001).
- Ràng buộc khác: không thêm kênh nghiệp vụ; không đổi `app/be/src/routes/channels.rs` ngoài phạm vi thử.

## Kiểm tra theo hiến pháp dự án (trước thiết kế)

Không có `.specify/memory/constitution.md`. Đối chiếu `CLAUDE.md`: giữ quyết định đã chốt (Reverb tự host, broadcasting qua queue), không đổi nghiệp vụ, không đụng tiền. ✅

## Giai đoạn 0 — Nghiên cứu

Xem `research.md`. Tóm tắt:

- **Quyết định**: driver queue `database`, `immediately` cho sự kiện cần đẩy ngay. **Lý do**: đã có trong `.env.example`, không thêm thành phần. **Phương án khác**: Redis (nâng cấp nếu chậm).
- **Quyết định**: Reverb là tiến trình riêng, đặt sau TLS khi production. **Lý do**: yêu cầu mục 1.4.

## Giai đoạn 1 — Thiết kế

- **Mô hình dữ liệu**: không có (spike không tạo bảng nghiệp vụ; bảng `jobs` của driver `database` do framework quản lý).
- **Hợp đồng giao diện**: không có (không thêm endpoint công khai).
- **Kịch bản khởi động nhanh**: xem `quickstart.md`.

## Kiểm tra theo hiến pháp dự án (sau thiết kế)

Không có constitution. Thiết kế không vi phạm quyết định đã chốt. ✅

## Cấu trúc dự án dự kiến

```text
app/be/
  src/...                      (route/lệnh thử phát sự kiện, tạm, gỡ hoặc giữ có tên rõ sau spike)
  tests/broadcast_spike.rs     (bài thử tích hợp, #[ignore] mặc định)
.specify/specs/N-03/
  evidence/                    (log chạy Reverb, queue worker, kết quả client WebSocket)
docs/yeu-cau-phi-chuc-nang.md  (mục 1.4 và 7: kết luận driver queue + cách chạy Reverb)
docs/lo-trinh.md               (không sửa ở bước này; do skill sora-new-feature đánh dấu)
```

## Rủi ro & ngoại lệ có lý do

- Lệnh Reverb của laravel-rust 0.1.6 có thể khác tên mặc định; sẽ kiểm chứng và ghi đúng.
- Sandbox có thể không chạy được MySQL hoặc Reverb đầy đủ; khi đó ghi rõ phần đã/chưa kiểm chứng, không khẳng định sai.
- Nếu spike vượt 3 giờ, dừng và ghi kết luận hiện có theo mục 1 của lộ trình.
