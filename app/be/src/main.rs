use std::process::ExitCode;

fn main() -> ExitCode {
    // Không tham số: chạy server. Có tên lệnh (vd. `migrate`): chạy lệnh console đó.
    app::configure().run()
}
