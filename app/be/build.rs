fn main() {
    // Cargo không tự phát hiện file migration/schema mới thêm; theo dõi thư mục để build lại.
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
}
