# Wiki note — Q-02
**Đã làm**: FE xem lịch sử giá món (dialog từ danh sách món admin).
**File**: `app/fe/src/lib/priceHistory.ts`, `components/admin/PriceHistoryDialog.vue`, `views/admin/MenuItemListView.vue`, test `__tests__/price-history.spec.ts`.
**Quyết định**: BE chưa có endpoint đọc; FE giả định `GET /api/menu-items/{id}/price-history` -> `{items:[...]}`. Cần hạng mục BE bổ sung trước khi dùng thật.
**Wiki**: trang lộ trình làn Q (Q-02 xong phía FE), trang FE admin.
