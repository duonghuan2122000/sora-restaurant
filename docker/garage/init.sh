#!/bin/sh
# Khởi tạo Garage một lần: layout, access key và bucket. Chạy lại không sao.
set -e
# CLI cần dạng <node id>@host:port. Node id là public key (32 byte) Garage ghi vào volume dùng chung.
KEY=/var/lib/garage/meta/node_key.pub
until [ -s "$KEY" ]; do sleep 1; done
ID=$(od -An -tx1 "$KEY" | tr -d ' \n')
export GARAGE_RPC_HOST="$ID@garage:3901"
# In lỗi ra log để biết vì sao chưa kết nối được, và dừng sau ~60 giây thay vì treo mãi.
n=0
until garage status; do
  n=$((n + 1))
  [ "$n" -ge 60 ] && echo "Không kết nối được Garage" >&2 && exit 1
  sleep 1
done
if ! garage bucket info sora-media >/dev/null 2>&1; then
  garage layout assign -z dc1 -c 1G "$ID"
  garage layout apply --version 1
  sleep 2
  garage key import --yes -n sora "$S3_ACCESS_KEY" "$S3_SECRET_KEY"
  garage bucket create sora-media
  garage bucket allow --read --write --owner sora-media --key sora
fi
# Cho đọc công khai và CORS (PUT từ FE) — chạy mỗi lần vì idempotent.
garage bucket website --allow sora-media
cat > /tmp/cors.json <<EOF
{"CORSRules":[{"AllowedOrigins":["${FRONTEND_URL:-http://localhost:5173}"],"AllowedMethods":["PUT","GET","HEAD"],"AllowedHeaders":["*"],"MaxAgeSeconds":3600}]}
EOF
AWS_ACCESS_KEY_ID="$S3_ACCESS_KEY" AWS_SECRET_ACCESS_KEY="$S3_SECRET_KEY" AWS_DEFAULT_REGION=garage \
  aws --endpoint-url http://garage:3900 s3api put-bucket-cors --bucket sora-media --cors-configuration file:///tmp/cors.json
