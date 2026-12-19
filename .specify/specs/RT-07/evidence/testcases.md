# Test case RT-07

| Task | Input | Expected / Actual | Kết quả |
|---|---|---|---|
| T001–T002 | Chuyển bàn rồi đóng bàn (BE test) | 1 sự kiện mỗi loại trên `session.{token}`, không lộ token; thao tác 409 không phát | PASS |
| T002 | Phiên bỏ trống 7 giờ, chạy `stale_sessions` | phát `TableSessionClosed` | PASS |
| T003 | `GET .../orders` sau chuyển bàn | `table_id`, `table_name` mới | PASS |
| T004 | `session-channel.spec.ts` (3 ca) | cảm ơn khi đóng; đổi bàn đúng khách; đồng bộ khi tải lại | PASS |
| T006 | E2E thật (BE + Reverb + Vite, agent-browser headless): quét QR, nhân viên chuyển rồi đóng bàn | trang khách đổi sang B02 (`result-moved.png`), rồi "Cảm ơn quý khách" (`result.png`) | PASS |

## Tổng kết

- FE `vitest run`: 81 file, 514/514 pass; `npm run build`, `npm run lint` qua.
- BE `cargo fmt --check`, `clippy --all-targets -D warnings` qua.
- BE `cargo test --no-fail-fast` trên MariaDB 12.3 local (Kiri chưa bật, không có MySQL 8): 407 pass, 2 fail:
  - `customer_branch_menu::menu_chi_xem_tra_dung_chi_nhanh_va_khong_tao_phien` (500)
  - `customer_menu::menu_duoc_cache_va_xoa_khi_doi_gia` (unwrap None)
  Cả hai thuộc phần menu, hạng mục này không sửa; nghi do khác biệt MariaDB, cần CI (MySQL 8) xác nhận.
- Sau lần chạy đầy đủ chỉ sửa 1 dòng theo clippy; chạy lại `close_session`, `move_session`, `session_table_realtime`: 10/10 pass.
