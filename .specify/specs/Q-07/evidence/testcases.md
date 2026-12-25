# Bằng chứng test — Q-07

Chạy `cargo test --test price_history` (file `app/be/tests/price_history.rs`, gồm cả test Q-01 cũ):

```
running 8 tests
........
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.08s
```

## Các ca Q-07 mới (5 ca)

1. `lich_su_gia_moi_nhat_truoc_gom_ca_gia_chung_va_rieng` — đổi giá chung rồi giá riêng chi nhánh → `GET /menu-items/{id}/price-history` trả 2 dòng, mới nhất (giá riêng) trước, đúng `branch_id`/`branch_name`/`changed_by`.
2. `lich_su_gia_mon_chua_doi_gia_tra_rong` — món vừa tạo, chưa đổi giá → `items: []`.
3. `lich_su_gia_mon_khong_ton_tai_404` — món không tồn tại → 404.
4. `manager_xem_duoc_du_chi_nhanh_doi_gia_rieng_khong_thuoc_minh` — Manager chỉ được giao một chi nhánh khác vẫn xem đủ lịch sử giá (gồm cả lần đổi giá riêng ở chi nhánh không thuộc mình).
5. `khach_bep_khong_xem_duoc_lich_su_gia` — chưa đăng nhập → 401; role `kitchen` → 403.

Toàn bộ `cargo test` (suite đầy đủ, không chỉ `price_history`): không có dòng `FAILED`/`panicked` trong log `cargo-test.log`. `cargo fmt --check` và `cargo clippy --all-targets -- -D warnings` đều sạch.

**Chưa kiểm chứng**: chưa chạy BE thật + thử trên trình duyệt với màn `PriceHistoryDialog.vue` (Q-02) để xác nhận hợp đồng khớp hoàn toàn khi render thật — chỉ đối chiếu tên trường qua code `app/fe/src/lib/priceHistory.ts`.
