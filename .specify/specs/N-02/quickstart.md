# Quickstart N-02

1. Chạy Garage đơn nút với `garage.toml` (region `garage`, S3 :3900, web :3902, admin :3903).
2. `garage layout assign/apply`, `garage bucket create sora-media sora-private`, `garage key create sora`, `garage bucket allow --read --write --owner <bucket> --key sora`, `garage bucket website --allow sora-media`.
3. Đặt `.env` (xem docs/yeu-cau-phi-chuc-nang.md mục 1.3), chạy `GARAGE_TEST=1 cargo test --test garage_spike -- --ignored --nocapture`.
4. Kỳ vọng: tải lên tạm OK; URL công khai trả 200; bucket riêng không chữ ký 403, có URL tạm 200; URL hết hạn bị từ chối.
