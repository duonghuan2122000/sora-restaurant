# Hợp đồng API: Quét QR mở/tham gia phiên bàn (F-02)

`POST /api/customer/scan/{token}` — công khai, không cần đăng nhập. `{token}` là `tables.qr_token` đọc từ mã QR.

## Thành công

- Tạo phiên mới: `201 Created`
- Tham gia phiên đang mở: `200 OK`

Thân phản hồi (cả hai trường hợp, cùng hình dạng):

```json
{
  "branch": { "id": 1, "code": "sora-q1", "name": "Sora Quận 1" },
  "table": { "id": 10, "name": "B01" },
  "session": { "token": "<mã phiên>", "status": "open" },
  "joined": false
}
```

- `joined`: `false` khi vừa tạo phiên mới (201), `true` khi tham gia phiên đang mở (200).

## Lỗi (dạng chuẩn N-12: `{code, message}`, không có `errors`)

| Trường hợp | HTTP | `code` |
|---|---|---|
| Không có bàn nào khớp `token` | 404 | `invalid_qr_token` |
| Bàn tồn tại nhưng `active = false` | 409 | `table_inactive` |
| Chi nhánh của bàn `status` khác `active` (`paused` hoặc `closed`) | 409 | `branch_unavailable` |

Thứ tự kiểm tra: token hợp lệ → bàn bật → chi nhánh hoạt động (dừng ở điều kiện đầu tiên không đạt).
