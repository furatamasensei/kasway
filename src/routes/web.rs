use laravel::prelude::*;

use crate::http::handlers::{docs, site, social};

pub fn routes(route: &mut Router) {
    route.get("/", site::home);
    route.get("/pricing", site::pricing);
    route.get("/developer", site::developer);
    route.get("/community", site::community);
    route.get("/resources", site::resources);
    route.get("/support", site::support);
    route.get("/terms", site::terms);
    route.get("/privacy", site::privacy);
    route.get("/access", site::access);
    route.get("/maintenance", site::maintenance);
    route.get("/sign-in", site::sign_in);
    route.get("/register", site::register);
    route.get("/oauth/authorize", site::oauth_authorize);

    route.prefix("/dashboard").group(|route| {
        route.get("/", site::dashboard_index);
        route.get("/stores", site::dashboard_stores);
        route.get("/stores/setup", site::dashboard_store_setup);
        route.get("/invoices", site::dashboard_invoices);
        route.get("/payment-links", site::dashboard_payment_links);
        route.get("/subscriptions", site::dashboard_subscriptions);
        route.get("/api-keys", site::dashboard_api_keys);
        route.get("/webhooks", site::dashboard_webhooks);
        route.get("/regional-pricing", site::dashboard_regional_pricing);
        route.get("/settings", site::dashboard_settings);
    });

    route.prefix("/products").group(|route| {
        route.get("/", site::products_index);
        route.get("/checkout", site::products_checkout);
        route.get("/payment-links", site::products_payment_links);
        route.get("/pos", site::products_pos);
        route.get("/kpr1-wallet", site::products_kpr1_wallet);
    });

    route.get("/blog", site::blog_index);
    route.get("/blog/{slug}", site::blog_show);

    route.get("/docs", site::docs_redirect);
    route.get("/api-reference", docs::show);

    route.get("/en", site::docs_en_root);
    route.get("/en/{*slug}", site::docs_en);
    route.get("/id", site::docs_id_root);
    route.get("/id/{*slug}", site::docs_id);

    route.get("/auth/google", social::redirect);
    route.get("/auth/google/callback", social::callback);

    route.fallback(async || laravel::abort(404));
}
