# Kế hoạch triển khai: Spike xác thực cho frontend tách riêng

**Mã PBI**: N-01
**Liên kết spec**: .specify/specs/N-01/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

| Hạng mục | Giá trị |
|---|---|
| Ngôn ngữ / Runtime | Rust 1.99 (BE), TypeScript/Node 22 (FE) |
| Framework / Thư viện chính | Laravel for Rust 0.1.6; Vue 3 + Pinia + vue-router |
| Lưu trữ dữ liệu | MySQL/MariaDB, bảng `users` tối thiểu |
| Kiểm thử | `cargo test` (`#[laravel::test]`), Vitest, kiểm tra tay có chụp ảnh |
| Nền tảng triển khai | FE tĩnh + BE cùng site (tên miền gốc) |
| Ràng buộc hiệu năng | Không đáng kể |
| Ràng buộc khác | Chỉ dùng tính năng có trong 0.1.6; không đổi quyết định đã chốt |

## Kiểm tra theo hiến pháp dự án (không có `.specify/memory/constitution.md`; đối chiếu `CLAUDE.md`)

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| Không multi-tenant, không thanh toán | ✅ | Không liên quan |
| API JSON, FE tách riêng, CORS theo `FRONTEND_URL` | ✅ | Dùng cấu hình sẵn |
| Vai trò owner/manager/staff/kitchen, khách không đăng nhập | ✅ | Vai trò để N-09/A-01 |
| Tài liệu bằng tiếng Việt, cập nhật `docs/` | ✅ | Ghi kết luận vào `docs/yeu-cau-phi-chuc-nang.md` |

## Giai đoạn 0 — Nghiên cứu

Xem `research.md`. Dự kiến chọn **cookie session (nhóm web) cùng site**; token là dự phòng.

## Giai đoạn 1 — Thiết kế

- `data-model.md`, `contracts/auth.md`, `quickstart.md`.

## Cấu trúc dự án dự kiến

```
app/be/database/migrations/<ts>_create_users_table.rs   (hoặc định dạng migration của framework)
app/be/src/models/{mod.rs,user.rs}                       User: Authenticatable
app/be/src/app.rs                                        bật session guard, web routes
app/be/src/routes/{web.rs,mod.rs}                        /auth/csrf, /auth/login, /auth/me, /auth/logout
app/be/src/http/handlers/auth.rs
app/be/src/config/cors.rs                                thêm path auth/*
app/be/src/testing.rs                                    bật refresh_database
app/be/tests/auth.rs                                     kiểm thử đăng nhập/me/đăng xuất
app/fe/src/lib/api.ts                                    credentials + XSRF header
app/fe/src/views/AuthSpikeView.vue + router              trang thử nghiệm
app/fe/src/__tests__/                                    test api/auth
docs/yeu-cau-phi-chuc-nang.md                            ghi kết luận (mục 7 -> đã chốt)
.specify/specs/N-01/evidence/                            ảnh + test case
```

## Rủi ro & ngoại lệ có lý do

- Framework beta: nếu session cross-origin không chạy được với cấu hình mặc định, chuyển sang token và ghi lý do vào docs.
- Môi trường cần MariaDB cục bộ (đã cài trong sandbox); cargo dùng toolchain `stable` nếu `1.99` không dùng được.
