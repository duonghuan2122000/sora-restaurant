use laravel::config::filesystems::{Filesystems, S3Disk};
use laravel::config::{self, Env};

/// Thêm đĩa `private`: bucket riêng tư cho file nội bộ (xuất báo cáo), cùng endpoint/khóa với đĩa `s3`.
#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);
    let get = |k: &str| env.get::<String>(k).unwrap_or_default();
    let region = env
        .get::<String>("AWS_DEFAULT_REGION")
        .unwrap_or_else(|| "garage".into());
    let mut disk = S3Disk::new(get("AWS_PRIVATE_BUCKET"), region)
        .credentials(get("AWS_ACCESS_KEY_ID"), get("AWS_SECRET_ACCESS_KEY"))
        .endpoint(get("AWS_ENDPOINT"));
    if env.get::<bool>("AWS_USE_PATH_STYLE_ENDPOINT").unwrap_or(false) {
        disk = disk.path_style();
    }
    filesystems.add_disk("private", disk);
    // Đĩa `s3_public`: cùng bucket nhưng ký URL bằng địa chỉ trình duyệt truy cập được (AWS_PUBLIC_ENDPOINT),
    // vì chữ ký gắn với host nên không thể đổi host sau khi ký. BE vẫn kết nối kho qua AWS_ENDPOINT nội bộ.
    let public_endpoint = env.get::<String>("AWS_PUBLIC_ENDPOINT").filter(|v| !v.is_empty());
    let mut public = S3Disk::new(get("AWS_BUCKET"), get("AWS_DEFAULT_REGION"))
        .credentials(get("AWS_ACCESS_KEY_ID"), get("AWS_SECRET_ACCESS_KEY"))
        .endpoint(public_endpoint.unwrap_or_else(|| get("AWS_ENDPOINT")));
    if env.get::<bool>("AWS_USE_PATH_STYLE_ENDPOINT").unwrap_or(false) {
        public = public.path_style();
    }
    if let Some(url) = env.get::<String>("AWS_URL").filter(|v| !v.is_empty()) {
        public = public.public_url(url);
    }
    filesystems.add_disk("s3_public", public);
    filesystems
}
