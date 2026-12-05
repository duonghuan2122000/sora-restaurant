# Kế hoạch triển khai: Quy ước lỗi JSON

**Mã PBI**: N-12
**Liên kết spec**: .specify/specs/N-12/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: Rust 2024, Laravel for Rust `=0.1.6` (`app/be`).
- Cơ chế sẵn có của framework (docs `errors.md`, `validation.md`): route nhóm `api` luôn trả lỗi JSON `{ "message": ... }`; lỗi nhập liệu (`InvalidInput`/`Valid<T>`) trả 422 `{ message, errors: { field: [..] } }`; `Status` derive + `abort!`/`abort_with` cho mã trạng thái; `Application::configure().with_errors(|errors, config| ...)` có `errors.render::<T>(..)`, `errors.respond(..)` (sửa mọi phản hồi lỗi), `errors.status::<T>(..)`.
- Lưu trữ dữ liệu: không.
- Kiểm thử: `#[laravel::test]` (xem `app/be/tests/api.rs`), `assert_status`/`assert_json_path`; chạy trên MySQL theo `app/be/CLAUDE.md`.
- Ràng buộc: thông báo tiếng Việt; không lộ chi tiết nội bộ khi `APP_DEBUG=false`; không đụng route làn khác (chỉ thêm mô-đun mới + một điểm đăng ký trong `src/app.rs`).

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`. Đối chiếu `CLAUDE.md`: tài liệu/comment tiếng Việt ✅; không đổi quyết định đã chốt ✅; cập nhật `docs/` ✅ (mục "Quy ước lỗi API" trong `docs/yeu-cau-phi-chuc-nang.md`).

## Giai đoạn 0 — Kết quả nghiên cứu

Xem `research.md`: dạng phản hồi `{ code, message, errors? }`, lớp bọc bằng `errors.respond` để phủ cả lỗi do framework sinh (404 route, 405, 401, 422, 500), kiểu `ApiError` cho lỗi nghiệp vụ, và cách xử lý thông báo validation mặc định tiếng Anh.

## Giai đoạn 1 — Thiết kế

- Hợp đồng: xem `contracts/error-response.md`.
- Mô hình dữ liệu: không có bảng; kiểu `ApiError` (mô tả trong hợp đồng).
- Khởi động nhanh: xem `quickstart.md`.

## Cấu trúc dự án dự kiến

```
app/be/src/http/error.rs      ApiError, ErrorCode, dựng JSON, bảng mã -> (status, thông báo VN)
app/be/src/http/mod.rs        thêm `pub mod error;`
app/be/src/app.rs             with_errors(error::configure) — chuẩn hóa mọi lỗi API
app/be/tests/errors.rs        test từng loại lỗi chung
docs/yeu-cau-phi-chuc-nang.md mục "Quy ước lỗi API"
```

## Rủi ro & ngoại lệ có lý do

- Thông báo built-in của validation là tiếng Anh: không dịch toàn cục được; quy ước bắt buộc mỗi `#[validate(...)]` đặt `.message("...")` tiếng Việt (nêu trong docs), còn lớp chuẩn hóa chỉ đảm bảo cấu trúc. Nếu khung có bảng dịch mặc định thì dùng, ghi vào research.
- API `errors.respond` có thể không cho đọc/ghi body dễ dàng: dự phòng là `errors.render::<T>` theo từng kiểu lỗi chính. Quyết định cuối ghi vào research khi triển khai.
- Máy build dùng toolchain stable 1.97 (`--ignore-rust-version`) vì 1.99 không cài được trong môi trường này.
