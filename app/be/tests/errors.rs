use laravel::testing::prelude::*;

#[laravel::test]
async fn duong_dan_khong_ton_tai_tra_not_found(app: Application) {
    app.get("/api/khong-co")
        .await
        .assert_not_found()
        .assert_json_path("code", "not_found")
        .assert_json_path("message", "Không tìm thấy.");
}

#[laravel::test]
async fn sai_phuong_thuc_tra_method_not_allowed(app: Application) {
    app.post("/api/health")
        .await
        .assert_status(405)
        .assert_json_path("code", "method_not_allowed");
}

#[laravel::test]
async fn chua_dang_nhap_tra_unauthenticated(app: Application) {
    app.get("/auth/me")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized()
        .assert_json_path("code", "unauthenticated")
        .assert_json_path("message", "Bạn chưa đăng nhập.");
}

#[laravel::test]
async fn loi_nhap_lieu_co_loi_theo_truong(app: Application) {
    app.post("/auth/login")
        .json(serde_json::json!({}))
        .header("Accept", "application/json")
        .await
        .assert_status(422)
        .assert_json_path("code", "validation_failed")
        .assert_json_path("message", "Dữ liệu không hợp lệ.")
        .assert_json_path("errors.email.0", "The email field is required.");
}
