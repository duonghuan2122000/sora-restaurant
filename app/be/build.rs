fn main() {
    // Cargo không tự phát hiện file migration mới thêm; theo dõi thư mục để build lại.
    println!("cargo::rerun-if-changed=database/migrations");
}
