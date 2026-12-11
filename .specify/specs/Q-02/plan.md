# Plan Q-02 (chế độ gọn)
- `app/fe/src/lib/priceHistory.ts`: kiểu, `fetchPriceHistory`, `sortNewestFirst`.
- `app/fe/src/components/admin/PriceHistoryDialog.vue`: dialog danh sách + trạng thái.
- `MenuItemListView.vue`: nút "Lịch sử giá" mở dialog.
- Rủi ro: endpoint BE chưa tồn tại -> cần hạng mục BE đọc lịch sử; FE đã sort phía client.
