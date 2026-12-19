use laravel::config::cors::{Allowed, Cors};
use laravel::config::{self, Env};
use laravel::time::ToSpan;

#[config::section]
fn cors(env: &Env) -> Cors {
    let origins: String = env
        .get("CORS_ALLOWED_ORIGINS")
        .unwrap_or_else(|| "http://localhost:3000".to_owned());

    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::Any,
        origins: Allowed::only(origins.split(',').map(str::trim).filter(|origin| !origin.is_empty())),
        origin_patterns: Vec::new(),
        headers: Allowed::Any,
        exposed_headers: Vec::new(),
        max_age: Some(10.minutes().into()),
        credentials: true,
    }
}
