//! Spike N-02: kiểm chứng Garage (S3-compatible) với ba khả năng — URL tải lên tạm, URL công khai,
//! URL tạm 5 phút. Cần Garage đang chạy, nên mọi test đều `#[ignore]`.
//!
//! Chạy: xem `.specify/specs/N-02/quickstart.md`.
//! Biến môi trường: `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_ENDPOINT`, `AWS_DEFAULT_REGION=garage`,
//! `AWS_USE_PATH_STYLE_ENDPOINT=true`, `GARAGE_PUBLIC_BUCKET`, `GARAGE_PRIVATE_BUCKET`, `GARAGE_PUBLIC_URL`
//! (URL công khai của bucket công khai, ví dụ `http://sora-media.web.garage.localhost:3902`).

use laravel::http::client;
use laravel::storage;
use laravel::testing::prelude::*;

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("thiếu biến môi trường {name}"))
}

fn app_with_bucket(bucket_var: &str, url: Option<String>) -> Application {
    let mut builder = app::testing::configure().with_env("AWS_BUCKET", env(bucket_var));
    if let Some(url) = url {
        builder = builder.with_env("AWS_URL", url);
    }
    builder.create()
}

fn public_app() -> Application {
    app_with_bucket("GARAGE_PUBLIC_BUCKET", Some(env("GARAGE_PUBLIC_URL")))
}

fn private_app() -> Application {
    app_with_bucket("GARAGE_PRIVATE_BUCKET", None)
}

const BODY: &[u8] = b"sora-garage-spike";

/// FR-001 + FR-002: tải lên bằng URL tạm, rồi đọc lại bằng URL công khai (không chữ ký).
#[laravel::test(app = public_app)]
#[ignore = "cần Garage đang chạy"]
async fn upload_url_then_public_url() -> laravel::Result<()> {
    let disk = storage::disk("s3")?;
    let path = "spike/n02-public.txt";

    let upload = disk.temporary_upload_url(path, 5.minutes()).await?;
    assert_eq!(upload.method, "PUT");
    let headers = upload
        .headers
        .iter()
        .map(|(k, v)| (k.as_str().to_string(), v.to_str().unwrap().to_string()));
    let response = client::put(upload.url.clone())
        .headers(headers)
        .body(BODY.to_vec(), "text/plain")
        .await?;
    assert!(response.successful(), "PUT lên URL tạm: {}", response.status());

    let public = disk.url(path).await?;
    let got = client::get(public.clone()).await?;
    assert_eq!(got.status(), 200, "GET {public}");
    assert_eq!(got.bytes().as_ref(), BODY);

    disk.delete(path).await?;
    Ok(())
}

/// FR-003 + FR-004: bucket riêng tư — không chữ ký bị từ chối, URL tạm 5 phút đọc được, URL hết hạn bị từ chối.
#[laravel::test(app = private_app)]
#[ignore = "cần Garage đang chạy"]
async fn private_bucket_temporary_url() -> laravel::Result<()> {
    let disk = storage::disk("s3")?;
    let path = "spike/n02-private.txt";
    disk.put(path, BODY.to_vec()).await?;

    // Không chữ ký: truy cập thẳng vào bucket riêng bị từ chối.
    let signed = disk.temporary_url(path, 5.minutes()).await?;
    // Framework tính hạn từ thời điểm gọi nên có thể là 299 hoặc 300 giây.
    assert!(
        signed.contains("X-Amz-Expires=300") || signed.contains("X-Amz-Expires=299"),
        "URL tạm phải hết hạn sau ~300 giây: {signed}"
    );
    let unsigned = signed.split('?').next().unwrap().to_string();
    let denied = client::get(unsigned).await?;
    assert!(
        denied.failed(),
        "không chữ ký phải bị từ chối, nhận {}",
        denied.status()
    );

    // Có chữ ký 5 phút: đọc được.
    let ok = client::get(signed).await?;
    assert_eq!(ok.status(), 200);
    assert_eq!(ok.bytes().as_ref(), BODY);

    // URL hết hạn (1 giây) bị từ chối.
    let short = disk.temporary_url(path, 1.seconds()).await?;
    std::thread::sleep(std::time::Duration::from_secs(3));
    let expired = client::get(short).await?;
    assert!(
        expired.failed(),
        "URL hết hạn phải bị từ chối, nhận {}",
        expired.status()
    );

    disk.delete(path).await?;
    Ok(())
}
