use laravel::config::cors::{Allowed, Cors};
use laravel::config::{self, Env};
use laravel::time::ToSpan;

/// Frontend chạy ở tên miền khác (FRONTEND_URL), nên cho phép nó gọi mọi nhóm route của API (không có tiền tố /api) và /broadcasting/auth.
#[config::section]
fn cors(env: &Env) -> Cors {
    let frontend = env
        .get::<String>("FRONTEND_URL")
        .unwrap_or_else(|| "http://localhost:5173".to_owned());

    Cors {
        paths: [
            "api", "auth", "branches", "brand", "customer", "menu", "realtime", "uploads", "users",
        ]
        .iter()
        .flat_map(|p| [p.to_string(), format!("{p}/*")])
        .chain(["broadcasting/auth".to_owned()])
        .collect(),
        methods: Allowed::Any,
        origins: Allowed::only([frontend.as_str()]),
        origin_patterns: Vec::new(),
        headers: Allowed::Any,
        exposed_headers: Vec::new(),
        max_age: Some(0.seconds().into()),
        credentials: true,
    }
}
