#!/bin/sh
# Khởi tạo Garage một lần: layout, access key và bucket. Chạy lại không sao.
set -e
export GARAGE_RPC_HOST=garage:3901
# In lỗi ra log để biết vì sao chưa kết nối được, và dừng sau ~60 giây thay vì treo mãi.
n=0
until garage status; do
  n=$((n + 1))
  [ "$n" -ge 60 ] && echo "Không kết nối được Garage" >&2 && exit 1
  sleep 1
done
if ! garage bucket info sora-media >/dev/null 2>&1; then
  ID=$(garage status | awk '/^[0-9a-f]{16}/{print $1; exit}')
  garage layout assign -z dc1 -c 1G "$ID"
  garage layout apply --version 1
  sleep 2
  garage key import --yes -n sora "$S3_ACCESS_KEY" "$S3_SECRET_KEY"
  garage bucket create sora-media
  garage bucket allow --read --write --owner sora-media --key sora
fi
