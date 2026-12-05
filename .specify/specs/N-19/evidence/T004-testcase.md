# Test case T004: kiểm tra workflow CI backend

| Bước | Input | Expected | Actual | Kết quả |
|---|---|---|---|---|
| YAML hợp lệ | parse workflow be-ci.yml | không lỗi | yaml ok | PASS |
| fmt | `cargo +stable fmt --check` trong app/be | exit 0 | rc=0 | PASS |
| clippy/test | cần rustc 1.99 + MySQL | chạy trên GitHub | Không chạy được cục bộ (rustc 1.99 không cài, không có MySQL/Docker) | CHƯA XÁC MINH — kiểm tra ở lần chạy CI của PR |

Log: T004-result.log
