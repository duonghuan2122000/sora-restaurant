use std::process::ExitCode;

// mimalloc xử lý nhiều allocation nhỏ, ngắn hạn trên nhiều thread của server nhanh hơn allocator mặc định.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    // Không tham số: chạy server. Có tên lệnh (vd. `migrate`): chạy lệnh console đó.
    app::configure().run()
}
