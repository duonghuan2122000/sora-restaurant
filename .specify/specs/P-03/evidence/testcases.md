# Bằng chứng test P-03
| Task | Đầu vào / mong đợi | Kết quả |
|---|---|---|
| T001 | Manager GET /menu/categories → 200; staff, kitchen → 403; ghi vẫn 403 | PASS |
| T002-T004 | own-items-view.spec.ts: nút theo trạng thái, lý do từ chối, 409 tải lại, form POST/PUT | PASS |
| T005 | Thủ công (BE + FE thật, 390px, Manager): tạo 3 món, gửi duyệt, hiện Từ chối kèm lý do (từ chối giả lập bằng SQL) | PASS, ảnh result.png |

Log tổng kết:
- vitest: 88 files, 537 tests passed; npm run build, npm run lint: qua
- cargo fmt --check, clippy -D warnings: qua
- cargo test --test categories --test own_items: 5 + 4 passed (không chạy toàn bộ cargo test, CI sẽ chạy)
