use app::models::User;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n0000000000";

fn image_bytes(w: u32, h: u32, format: image::ImageFormat) -> Vec<u8> {
    let mut seed: u32 = 7;
    let img = image::ImageBuffer::from_fn(w, h, |_, _| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        image::Rgb([(seed >> 24) as u8, (seed >> 16) as u8, (seed >> 8) as u8])
    });
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(img).write_to(&mut out, format).unwrap();
    out.into_inner()
}
const UUID: &str = "123e4567-e89b-42d3-a456-426614174000";

async fn login(app: &Application) -> laravel::Result<TestResponse> {
    create!(User {
        name: "Owner",
        email: "owner@sora.test",
        password: "secret-pass",
        role: "owner"
    })
    .await?;
    Ok(app
        .post("/auth/login")
        .json(serde_json::json!({"login": "owner@sora.test", "password": "secret-pass"}))
        .await)
}

fn presign_body(content_type: &str, size: i64) -> serde_json::Value {
    serde_json::json!({"purpose": "item", "content_type": content_type, "size": size})
}

#[laravel::test]
async fn chua_dang_nhap_bi_tu_choi(app: Application) {
    app.post("/uploads/presign")
        .header("Accept", "application/json")
        .json(presign_body("image/png", 10))
        .await
        .assert_unauthorized();
    app.post("/uploads/confirm")
        .header("Accept", "application/json")
        .json(serde_json::json!({"key": "x"}))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn presign_hop_le_tra_url_tai_len(app: Application) -> laravel::Result<()> {
    storage::fake("s3")?;
    storage::fake("s3_public")?;
    let login = login(&app).await?;

    let response = app
        .post("/uploads/presign")
        .with_cookies_from(&login)
        .json(presign_body("image/webp", 5 * 1024 * 1024))
        .await;
    response
        .assert_ok()
        .assert_json_path("expires_in", 300)
        .assert_json_path("upload.method", "PUT");
    let key = response.json()["key"].as_str().unwrap().to_string();
    assert!(key.starts_with("uploads/item/") && key.ends_with(".webp"), "{key}");
    Ok(())
}

#[laravel::test]
async fn presign_tu_choi_sai_loai_qua_co_hoac_sai_muc_dich(app: Application) -> laravel::Result<()> {
    storage::fake("s3")?;
    storage::fake("s3_public")?;
    let login = login(&app).await?;

    for (body, field) in [
        (presign_body("image/gif", 10), "content_type"),
        (presign_body("application/pdf", 10), "content_type"),
        (presign_body("image/png", 5 * 1024 * 1024 + 1), "size"),
        (presign_body("image/png", 0), "size"),
        (
            serde_json::json!({"purpose": "avatar", "content_type": "image/png", "size": 10}),
            "purpose",
        ),
    ] {
        app.post("/uploads/presign")
            .with_cookies_from(&login)
            .json(body)
            .await
            .assert_status(422)
            .assert_json_path("code", "validation_failed")
            .assert_json_structure(serde_json::json!({ "errors": { field: ["*"] } }));
    }
    Ok(())
}

#[laravel::test]
async fn confirm_anh_lon_duoc_nen_webp_vuong(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    storage::fake("s3_public")?;
    let login = login(&app).await?;
    let key = format!("uploads/logo/{UUID}.jpg");
    disk.put(&key, image_bytes(1400, 1000, image::ImageFormat::Jpeg))
        .await?;

    let webp_key = format!("uploads/logo/{UUID}.webp");
    let response = app
        .post("/uploads/confirm")
        .with_cookies_from(&login)
        .json(serde_json::json!({ "key": key }))
        .await;
    response
        .assert_ok()
        .assert_json_path("path", webp_key.as_str())
        .assert_json_path("content_type", "image/webp");
    assert!(response.json()["size"].as_u64().unwrap() <= 300 * 1024);
    disk.assert_missing(&key).await;
    disk.assert_exists(&webp_key).await;

    // Xác nhận lại ảnh WebP đã xử lý: giữ nguyên.
    app.post("/uploads/confirm")
        .with_cookies_from(&login)
        .json(serde_json::json!({ "key": webp_key }))
        .await
        .assert_ok()
        .assert_json_path("path", webp_key.as_str());
    Ok(())
}

#[laravel::test]
async fn confirm_anh_hong_bi_xoa(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    storage::fake("s3_public")?;
    let login = login(&app).await?;
    let key = format!("uploads/logo/{UUID}.png");
    disk.put(&key, PNG.to_vec()).await?;

    app.post("/uploads/confirm")
        .header("Accept", "application/json")
        .with_cookies_from(&login)
        .json(serde_json::json!({ "key": key }))
        .await
        .assert_status(422);
    disk.assert_missing(&key).await;
    Ok(())
}

#[laravel::test]
async fn confirm_chua_tai_len_tra_404(app: Application) -> laravel::Result<()> {
    storage::fake("s3")?;
    storage::fake("s3_public")?;
    let login = login(&app).await?;
    app.post("/uploads/confirm")
        .header("Accept", "application/json")
        .with_cookies_from(&login)
        .json(serde_json::json!({ "key": format!("uploads/cover/{UUID}.jpg") }))
        .await
        .assert_status(404)
        .assert_json_path("code", "not_found");
    Ok(())
}

#[laravel::test]
async fn confirm_noi_dung_sai_bi_xoa(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    storage::fake("s3_public")?;
    let login = login(&app).await?;
    let key = format!("uploads/item/{UUID}.png");
    disk.put(&key, b"GIF89a not a png".to_vec()).await?;

    app.post("/uploads/confirm")
        .header("Accept", "application/json")
        .with_cookies_from(&login)
        .json(serde_json::json!({ "key": key }))
        .await
        .assert_status(422)
        .assert_json_path("code", "validation_failed");
    disk.assert_missing(&key).await;
    Ok(())
}

#[laravel::test]
async fn confirm_qua_5mb_bi_xoa(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    storage::fake("s3_public")?;
    let login = login(&app).await?;
    let key = format!("uploads/item/{UUID}.png");
    let mut big = PNG.to_vec();
    big.resize(5 * 1024 * 1024 + 1, 0);
    disk.put(&key, big).await?;

    app.post("/uploads/confirm")
        .header("Accept", "application/json")
        .with_cookies_from(&login)
        .json(serde_json::json!({ "key": key }))
        .await
        .assert_status(422);
    disk.assert_missing(&key).await;
    Ok(())
}

#[laravel::test]
async fn confirm_key_sai_mau_bi_tu_choi(app: Application) -> laravel::Result<()> {
    storage::fake("s3")?;
    storage::fake("s3_public")?;
    let login = login(&app).await?;
    for key in [
        "../etc/passwd",
        "uploads/item/../x.png",
        "private/item/a.png",
        "uploads/item/abc.png",
    ] {
        app.post("/uploads/confirm")
            .with_cookies_from(&login)
            .json(serde_json::json!({ "key": key }))
            .await
            .assert_status(422)
            .assert_json_path("code", "validation_failed");
    }
    Ok(())
}
