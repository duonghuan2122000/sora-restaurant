# B-11 wiki-note
- Đã làm: URL ký tải lên/hiển thị ảnh dùng địa chỉ công khai `AWS_PUBLIC_ENDPOINT` tách khỏi `AWS_ENDPOINT` nội bộ (đĩa `s3_public`); CORS bucket và web endpoint Garage.
- Code chính: app/be/src/config/filesystems.rs, app/be/src/http/handlers/uploads.rs, app/be/tests/uploads.rs, docker-compose.yml, docker/garage/{init.sh,garage.toml,Dockerfile.init}, app/be/.env.example.
- Tài liệu đã sửa trong PR: docs/yeu-cau-phi-chuc-nang.md mục 1.3 (thêm `AWS_PUBLIC_ENDPOINT`, vai trò `s3_public`, CORS bucket).
- Quyết định: ảnh đọc công khai qua web endpoint Garage (cổng 3902, `AWS_URL=http://sora-media.web.garage.localhost:3902`); CORS bucket đặt bằng aws-cli trong garage-init, origin = FRONTEND_URL; thiếu `AWS_PUBLIC_ENDPOINT` thì fallback `AWS_ENDPOINT`.
- Test: thêm 2 test hồi quy trong app/be/tests/uploads.rs (presign dùng host công khai, URL hiển thị dùng `AWS_URL`); uploads 11/11, roles 4/4, fmt/clippy qua.
- Đã xác minh T007 (2026-12-19, Docker Kiri + agent-browser headless): tải logo ở `/admin/brand` lên Garage qua `localhost:3900` thành công (preflight 200, PUT 200), ảnh hiển thị qua web endpoint 3902 và còn sau khi lưu + mở lại; bằng chứng ở `.specify/specs/B-11/evidence/testcases.md` TC-007 và `evidence/result.png`.
- Còn ngoài phạm vi: `sora-private` cho R-08 chưa có bucket/URL công khai.
- Wiki nên cập nhật: cong-nghe/luu-tru-file.md (đĩa `s3_public`, `AWS_PUBLIC_ENDPOINT`, CORS bucket, web endpoint 3902), cong-nghe/kien-truc-cong-nghe.md (biến môi trường), lo-trinh/trang-thai-code.md (đánh ✅ B-11 — đã xác minh Docker + trình duyệt).
