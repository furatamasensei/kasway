use laravel::testing::prelude::*;

use crate::support::kasway;

#[laravel::test(app = kasway)]
async fn serves_openapi_spec(app: Application) {
    let response = app.get("/api/openapi.json").await;
    response
        .assert_ok()
        .assert_header("content-type", "application/json; charset=utf-8")
        .assert_json_path("openapi", "3.1.0")
        .assert_json_path("info.title", "Kasway API");

    let spec = response.json();
    let paths = spec["paths"].as_object().unwrap();
    for path in [
        "/register",
        "/checkout/invoices/{invoice}",
        "/explorer/invoices/{invoice}",
        "/arbitration/evaluators",
        "/stores/{store}/invoices",
        "/admin/overview",
        "/internal/indexer-checkpoints",
    ] {
        assert!(paths.contains_key(path), "missing path {path}");
    }
}

#[laravel::test(app = kasway)]
async fn serves_scalar_docs_at_api_reference(app: Application) {
    app.get("/api-reference")
        .await
        .assert_ok()
        .assert_see("@scalar/api-reference")
        .assert_see("/api/openapi.json");
}

#[laravel::test(app = kasway)]
async fn redirects_docs_to_english_introduction(app: Application) {
    app.get("/docs")
        .await
        .assert_redirect()
        .assert_header("location", "/en/getting-started/introduction");
}
