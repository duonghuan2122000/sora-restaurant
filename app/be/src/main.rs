use std::process::ExitCode;

// mimalloc xử lý nhiều allocation nhỏ, ngắn hạn trên nhiều thread của server nhanh hơn allocator mặc định.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    app::configure().run()
}
