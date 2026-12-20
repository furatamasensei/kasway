use laravel::testing::prelude::*;

use crate::support::kasway;

#[laravel::test(app = kasway)]
async fn renders_marketing_pages_with_inertia(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("Home");

    app.get("/pricing")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Pricing");

    app.get("/products/checkout")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Products/Checkout");

    app.get("/developer")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Developer");
}

#[laravel::test(app = kasway)]
async fn renders_blog_index_and_post(app: Application) {
    app.get("/blog")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Blog/Index");

    app.get("/blog/why-we-built-the-rail-on-covenants-not-custody")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Blog/Show");
}

#[laravel::test(app = kasway)]
async fn renders_bilingual_docs_and_returns_404_for_missing_slug(app: Application) {
    app.get("/en/getting-started/introduction")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Docs/Show");

    app.get("/id/getting-started/introduction")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Docs/Show");

    app.get("/en/does-not-exist/page").await.assert_not_found();
}

#[laravel::test(app = kasway)]
async fn renders_auth_and_merchant_dashboard_pages_with_inertia(app: Application) {
    let cases = [
        ("/sign-in", "Auth/SignIn"),
        ("/register", "Auth/Register"),
        ("/dashboard", "Dashboard/Index"),
        ("/dashboard/stores", "Dashboard/Stores"),
        ("/dashboard/stores/setup", "Dashboard/StoreSetup"),
        ("/dashboard/invoices", "Dashboard/Invoices"),
        ("/dashboard/payment-links", "Dashboard/PaymentLinks"),
        ("/dashboard/subscriptions", "Dashboard/Subscriptions"),
        ("/dashboard/api-keys", "Dashboard/ApiKeys"),
        ("/dashboard/webhooks", "Dashboard/Webhooks"),
        ("/dashboard/regional-pricing", "Dashboard/RegionalPricing"),
        ("/dashboard/settings", "Dashboard/Settings"),
    ];

    for (path, component) in cases {
        app.get(path).await.assert_ok().assert_inertia().component(component);
    }
}
