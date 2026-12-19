# Hợp đồng API: Menu chỉ xem theo mã chi nhánh (D-09)

`GET /api/customer/branches/{code}/menu` — công khai, không cần đăng nhập, không tạo phiên bàn.

`{code}` là `branches.code` (a-z, 0-9, `-`). Không cần mã bàn/token.

## Thành công (200 OK)

```json
{
  "branch": { "id": 1, "code": "sora-q1", "name": "Sora Quận 1" },
  "categories": [
    {
      "id": 1,
      "name": "Khai vị",
      "items": [
        {
          "id": 101,
          "category_id": 1,
          "name": "Gỏi cuốn tôm thịt",
          "price": 45000,
          "compare_price": null,
          "image_url": null,
          "station": "quay",
          "sold_out": false,
          "window": null
        }
      ]
    }
  ]
}
```

- `categories` cùng hình dạng với `GET /api/customer/sessions/{token}/menu` (lấy từ cache `menu_cache::for_branch`); danh mục không có món thì không xuất hiện.
- Không trả `table`/`session`; không ghi DB, không tạo `table_sessions`.

## Lỗi (dạng chuẩn N-12: `{code, message}`, không có `errors`)

| Trường hợp | HTTP | `code` |
|---|---|---|
| Không có chi nhánh nào khớp `code` | 404 | `invalid_branch_code` |
| Chi nhánh `status != 'active'` (`paused` hoặc `closed`) | 409 | `branch_unavailable` |

Thứ tự kiểm tra: mã chi nhánh hợp lệ → chi nhánh hoạt động.

## Phía FE

- Đường dẫn QR chung: `<origin>/m/b/<mã-chi-nhánh>` (route `customer-branch-menu`, `BranchMenuView.vue`).
- Tải QR: `downloadQr(branchQrUrl(origin, branchCode), 'chi-nhanh', 'png' | 'svg')` → `qr-chi-nhanh.png` / `qr-chi-nhanh.svg`.
