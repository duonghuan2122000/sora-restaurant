# Plan F-13
- `lib/customerMenu.ts`: thêm `available_now?`, `sale_from?` vào MenuItem; hàm `isOrderable(item, branchOpen)`.
- `MenuItemCard/MenuItemList`: prop `branchOpen`, khóa chọn + nhãn "Bán từ".
- `CustomerHomeView`: truyền `header.open`, khóa "Xem giỏ" khi đóng cửa.
- Test: `__tests__/menuOutOfHours.spec.ts`.
