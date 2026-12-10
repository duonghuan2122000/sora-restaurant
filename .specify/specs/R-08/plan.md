# Plan: R-08 (chế độ gọn)

- `app/be/src/http/handlers/reports.rs`: tách `revenue_data` dùng chung; thêm `export_revenue`.
- `app/be/src/routes/web.rs`: thêm route export.
- `app/be/src/config/filesystems.rs` (mới) + `mod.rs`: đĩa `private` kiểu `S3Disk`, cùng endpoint/khóa với `s3`, bucket `AWS_PRIVATE_BUCKET`.
- `.env.example`: `AWS_PRIVATE_BUCKET`.
- Rủi ro: CSV chỉ chứa số và ngày nên không cần escape; file không tự xóa (dọn bằng lifecycle bucket).
