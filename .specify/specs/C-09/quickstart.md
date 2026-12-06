# Quickstart: C-09

1. `cd app/be && cargo run -- migrate` — chạy migration `option_groups`, `options`.
2. Đăng nhập Owner (`owner@sora.test` / `password` ở DB seed).
3. `POST /menu/option-groups` `{ "name": "Mức đường", "min_select": 1, "max_select": 1 }` → 201.
4. `POST /menu/option-groups/{id}/options` `{ "name": "50%", "price_delta": 0 }` → 201; lặp lại với "0%", "100%".
5. `GET /menu/option-groups/{id}` → thấy đủ 3 lựa chọn theo thứ tự đã thêm.
6. `PUT /menu/option-groups/{id}/options/{option_id}` `{ "sold_out": true }` → 200, `sold_out: true`.
7. `DELETE /menu/option-groups/{id}` → 204; `GET /menu/option-groups` không còn thấy nhóm này.
