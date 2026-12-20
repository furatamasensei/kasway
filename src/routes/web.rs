use laravel::prelude::*;

use crate::http::handlers::{docs, social};

pub fn routes(route: &mut Router) {
    route.get("/docs", docs::show);
    route.get("/auth/google", social::redirect);
    route.get("/auth/google/callback", social::callback);

    route.fallback(async || laravel::abort(404));
}
