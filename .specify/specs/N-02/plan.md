# Kế hoạch triển khai: Spike lưu file trên Garage

**Mã PBI**: N-02
**Liên kết spec**: .specify/specs/N-02/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: Rust (rust-version 1.99, edition 2024), Laravel for Rust 0.1.6, feature `s3`.
- Lưu trữ file: Garage (S3-compatible) qua disk `s3` (`AWS_ENDPOINT`, `AWS_USE_PATH_STYLE_ENDPOINT=true`, `AWS_DEFAULT_REGION=garage`).
- API dùng: `storage::disk("s3")?.url(..)`, `storage::temporary_url(.., 5.minutes())`, `storage::temporary_upload_url(.., 5.minutes())`.
- Kiểm thử: bài thử tích hợp `#[ignore]` chạy khi có Garage (biến `GARAGE_TEST=1`), kết quả ghi làm bằng chứng.
- Hai bucket: `sora-media` (đọc công khai qua `website`/chính sách của Garage) và `sora-private`.
- Ràng buộc: không xây API nghiệp vụ; chỉ spike + tài liệu.

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`. Đối chiếu `CLAUDE.md`: không đổi quyết định đã chốt (Garage, disk s3), tiền/nghiệp vụ không liên quan. ✅

## Giai đoạn 0 — Kết quả nghiên cứu

Xem `research.md`.

## Giai đoạn 1 — Thiết kế

- Không có mô hình dữ liệu, không có hợp đồng API.
- Kịch bản chạy thử: `quickstart.md`.

## Cấu trúc dự án dự kiến

- `app/be/tests/garage_spike.rs` — bài thử 3 khả năng (ignore mặc định).
- `.specify/specs/N-02/evidence/` — log chạy + test case.
- `docs/yeu-cau-phi-chuc-nang.md` mục 1.3 — cập nhật cấu hình đã kiểm chứng; gỡ ghi chú rủi ro tương ứng.

## Rủi ro & ngoại lệ có lý do

- Môi trường sandbox có thể không chạy được Garage/Rust 1.99; khi đó ghi rõ phần đã/chưa kiểm chứng, không khẳng định sai.
