# K-06 — Chế độ gộp món (wiki-note)

- Làm: hàm `mergeItems` trong `app/fe/src/lib/kdsCards.ts`; checkbox "Gộp món" ở `views/kds/KdsBoardView.vue` hiện danh sách gộp "Phở bò × 7 — B1, B2" thay cho lưới thẻ.
- Quy tắc: gộp theo tên + tùy chọn (optionLabels) + ghi chú (trim, rỗng = null); khác thì tách dòng. Gộp trên toàn bộ món đang hiển thị (mọi lượt gọi).
- Test: `app/fe/src/__tests__/kds-board.spec.ts` (unit mergeItems + view).
- Wiki nên cập nhật: trang KDS (cong-nghe / nghiep-vu liên quan bếp), lộ trình K-06.
