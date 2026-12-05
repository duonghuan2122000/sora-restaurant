# Mô hình dữ liệu mẫu N-11

Không đổi cấu trúc bảng. Dữ liệu nạp:

| Bảng | Bản ghi |
|---|---|
| brand_settings | 1: name "Sora" |
| branches | `sora-q1` "Sora Quận 1", `sora-q3` "Sora Quận 3" (active, auto_confirm=false, ordering_enabled=true) |
| users | owner `owner@sora.test` 0900000001; manager `manager@sora.test` 0900000002; staff `staff@sora.test` 0900000003; kitchen `kitchen@sora.test` 0900000004; active=true; mật khẩu mẫu `password` (bcrypt) |
| user_branches | manager→q1 và q3; staff→q1; kitchen→q1 (station trống); owner không có |
