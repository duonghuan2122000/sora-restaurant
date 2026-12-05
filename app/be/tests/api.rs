use laravel::testing::prelude::*;

#[laravel::test]
async fn health_returns_ok(app: Application) {
    app.get("/api/health")
        .await
        .assert_ok()
        .assert_json_path("status", "ok");
}
