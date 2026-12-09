# Plan: E-14
- Sửa destroy trong app/be/src/http/handlers/branch_item_prices.rs: UPDATE thêm AND price IS NOT NULL, chỉ ghi record_price_change + log khi rows_affected >= 1.
- Test app/be/tests/branch_item_prices.rs: 2 request reset đồng thời, audit branch_item.price đúng 2 dòng.
