# T001 — Dựng Garage đơn nút để thử

Môi trường thử: không có Docker daemon, host tải binary chính thức bị chặn, nên Garage 2.6.0 được dựng từ crate:
`cargo +stable install garage --version 2.6.0 --locked`.

`garage.toml` (đường dẫn dữ liệu rút gọn):

```toml
metadata_dir = "<meta>"
data_dir = "<data>"
db_engine = "lmdb"
replication_factor = 1
rpc_bind_addr = "127.0.0.1:3901"
rpc_public_addr = "127.0.0.1:3901"
rpc_secret = "<64 ký tự hex>"
[s3_api]
s3_region = "garage"
api_bind_addr = "127.0.0.1:3900"
root_domain = ".s3.garage.localhost"
[s3_web]
bind_addr = "127.0.0.1:3902"
root_domain = ".web.garage.localhost"
index = "index.html"
[admin]
api_bind_addr = "127.0.0.1:3903"
admin_token = "<token>"
```

Lệnh khởi tạo:

```sh
garage layout assign -z dc1 -c 1G <node-id> && garage layout apply --version 1
garage bucket create sora-media
garage bucket create sora-private
garage key create sora
garage bucket allow --read --write --owner sora-media --key sora
garage bucket allow --read --write --owner sora-private --key sora
garage bucket website --allow sora-media      # đọc công khai qua web endpoint :3902
```

Để phân giải `sora-media.web.garage.localhost` trong sandbox đã thêm `127.0.0.1 sora-media.web.garage.localhost` vào `/etc/hosts`.
