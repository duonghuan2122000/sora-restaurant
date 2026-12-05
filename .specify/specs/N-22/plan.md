# Kế hoạch triển khai: Nén ảnh WebP ≤ 300 KB, cắt vuông

**Mã PBI**: N-22 · **Spec**: [spec.md](spec.md)

## Bối cảnh kỹ thuật

- Backend `app/be`. Framework không có xử lý ảnh → thêm crate `image` (giải mã JPEG/PNG/WebP, cắt, resize) và `webp` (mã hóa WebP lossy qua libwebp; `image` chỉ mã hóa lossless nên khó đạt ≤ 300 KB với ảnh chụp).
- Logic thuần (không I/O) đặt ở `src/services/images.rs` để unit test không cần DB/kho; handler `confirm` (N-21) gọi sau bước kiểm tra byte đầu.

## Quyết định

- `normalize(bytes) -> Result<Option<Vec<u8>>>`: giải mã → cắt vuông giữa theo cạnh ngắn → nếu cạnh > 1200 thì resize Lanczos3 về 1200 → mã hóa lossy chất lượng 82, giảm 8 mỗi lần tới tối thiểu 30; nếu vẫn > 300 KB thì thu nhỏ cạnh 0.8 lần và lặp.
- Ảnh WebP đã vuông và ≤ 300 KB: giữ nguyên (trả `None`), tránh nén lại.
- Confirm: nếu có kết quả mới → `put` lên key `.webp` (cùng uuid), xóa key gốc nếu khác; trả `path/url/content_type=image/webp/size` mới. Giải mã lỗi → xóa file, 422 `errors.key`.
- Confirm lại key gốc đã bị xóa → 404 (chấp nhận); confirm lại key `.webp` đã xử lý → giữ nguyên.

## Cấu trúc file

- `app/be/Cargo.toml` (+`image`, `webp`), `src/services/{mod,images}.rs` (mới), `src/lib.rs`, sửa `src/http/handlers/uploads.rs`, `tests/uploads.rs`, `docs/yeu-cau-phi-chuc-nang.md`.

## Kiểm thử

Unit test `services::images` (ảnh lớn → vuông, ≤ 300 KB, WebP; ảnh nhỏ không phóng to; webp nhỏ giữ nguyên; rác → lỗi). Test tích hợp `tests/uploads.rs` cho confirm với ảnh JPEG lớn (cần MySQL).
