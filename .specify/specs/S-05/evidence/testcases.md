# Bằng chứng test: API hủy món (S-05)

## T001 (kiểm tra nền tảng)

- Cột `order_items.cancel_reason`, `cancelled_by`, `cancelled_at` đã có sẵn trong migration H-01 (`2026_12_06_000041_create_order_items_table.rs`); `audit::record` (N-10) đã có trong `app/be/src/audit.rs`. Không tạo migration mới. **PASS**.

## T002–T003 (BE: test tích hợp + handler + route)

File test: `app/be/tests/service_batches.rs` (5 test S-05 mới, tổng 10 test của file). Endpoint `POST /branches/{branch}/order-items/{id}/cancel`.

1. **T002a `nhan_vien_huy_mon_cho_xac_nhan_khong_can_ly_do_va_ghi_nhat_ky`** — Staff hủy món `pending` với body `{}` → 200 `{id, status:"cancelled", cancel_reason:null, cancelled_by:uid}`; DB: `status='cancelled'`, `cancel_reason=NULL`, `cancelled_by=uid`, `cancelled_at` có giá trị; `audit_logs`: 1 dòng `action='order_item.cancel'`, `entity='order_item'`, `entity_id=item`, đúng `user_id`/`branch_id`, `before.status='pending'`, `after.status='cancelled'`; hủy lần hai → 409 `item_not_cancellable`, không ghi thêm nhật ký. Actual: khớp. **PASS**.
2. **T002b `quan_ly_va_chu_huy_mon_dang_lam_bat_buoc_ly_do`** — Manager hủy món `cooking`: thiếu `reason`, toàn khoảng trắng, hoặc 501 ký tự → 422 có `errors.reason`, món vẫn `cooking`; kèm `reason: "  hết nguyên liệu  "` → 200, `cancel_reason='hết nguyên liệu'` (đã trim), `cancelled_by=mid`; audit `after.cancel_reason='hết nguyên liệu'`. Actual: khớp. **PASS**.
3. **T002c `chu_huy_duoc_mon_dang_lam_va_nhan_vien_thi_khong`** — Staff hủy món `cooking` kèm lý do → 403 `forbidden`, món vẫn `cooking`, 0 audit; Owner hủy món `cooking` kèm lý do → 200, `cancelled_by=oid`. Actual: khớp. **PASS**.
4. **T002d `khong_huy_duoc_mon_da_xong_phien_dong_chi_nhanh_khac_va_khoi_bep`** — Món `ready`/`served` → 409 `item_not_cancellable`; món chi nhánh khác → 404; Manager không được giao chi nhánh khác → 403; phiên `closed` → 409 `session_closed`; Kitchen → 403. Actual: khớp. **PASS**.
5. **T002e `ly_do_qua_dai_bi_tu_choi_ke_ca_mon_cho_xac_nhan`** — Món `pending` kèm lý do 501 ký tự hoặc `reason` không phải chuỗi → 422 `errors.reason`. Actual: khớp. **PASS**.

Lệnh chạy: `cargo test --test service_batches` → `test result: ok. 10 passed; 0 failed`.

Lỗi đã gặp và cách sửa (retry lần 1): test đầu tiên decode `cancelled_at` kiểu `DATETIME` thành `String` → panic ở test; sửa query test dùng `CAST(cancelled_at AS CHAR)`; chạy lại 10/10 pass.

## T004 (xác minh tổng thể)

```
cargo fmt --check                                 → OK
cargo clippy --all-targets -- -D warnings         → OK (Finished dev profile, không cảnh báo)
cargo test                                        → 68 test binary ok, 364 test passed, 0 failed
  service_batches                                 → 10 passed; 0 failed
```

Ghi chú môi trường (không phải lỗi code): lần chạy `cargo test` đầu tiên dùng chung `build-dir` với agent song song khác trong cùng máy → binary `staff_status` không chạy được (`could not execute process`, file bị khóa), lần sau lỗi link `exit code 1104`; đã chạy lại với `CARGO_BUILD_BUILD_DIR` riêng (`app/be/target`) và MySQL 8 container riêng cổng 3316 → toàn bộ qua. `staff_status` chạy riêng cũng 6/6 pass.

Không có thay đổi giao diện (BE-only) nên không chạy `agent-browser` và không có `result.png`.
