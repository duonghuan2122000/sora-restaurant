#!/bin/sh
# Khởi tạo Garage một lần: layout, access key và bucket. Chạy lại không sao.
set -e
export GARAGE_RPC_HOST=garage:3901
until garage status >/dev/null 2>&1; do sleep 1; done
if ! garage bucket info sora-media >/dev/null 2>&1; then
  ID=$(garage status | awk '/^[0-9a-f]{16}/{print $1; exit}')
  garage layout assign -z dc1 -c 1G "$ID"
  garage layout apply --version 1
  sleep 2
  garage key import --yes -n sora "$S3_ACCESS_KEY" "$S3_SECRET_KEY"
  garage bucket create sora-media
  garage bucket allow --read --write --owner sora-media --key sora
fi
