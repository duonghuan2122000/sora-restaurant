# Plan F-08
- Thêm app/fe/src/lib/searchText.ts: foldVietnamese (NFD, bỏ dấu, đ->d), matchesQuery (mọi từ khớp).
- Sửa app/fe/src/views/placeholder/CustomerHomeView.vue: ô input search, categories thành computed lọc theo query.
- Test: app/fe/src/__tests__/searchText.spec.ts.
- Rủi ro: chỉ lọc dữ liệu giả; khi nối API E-11 giữ nguyên hàm lọc.
