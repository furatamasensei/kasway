use app::http::guards;
use app::models::{Store, User};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{self, kasway};

#[laravel::test(app = kasway)]
async fn merchants_register_sign_in_and_sign_out(app: Application) {
    let credentials = json!({ "name": "Ada", "email": "Ada@Example.com", "password": "correct horse", "token": "x" });

    app.post("/api/register")
        .json(&credentials)
        .await
        .assert_created()
        .assert_json_missing_path("password");
    app.post("/api/register")
        .json(&credentials)
        .await
        .assert_invalid(&["email"]);
    app.post("/api/login")
        .json(json!({ "email": "ada@example.com", "password": "wrong horse", "token": "x" }))
        .await
        .assert_invalid(&["email"]);

    let login = app.post("/api/login").json(&credentials).await;
    login
        .assert_ok()
        .assert_json_path("is_admin", false)
        .assert_json_path("onboarded", false);
    let token = login.json()["token"].as_str().unwrap().to_owned();

    app.get("/api/user").await.assert_status(401);
    app.get("/api/user")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("email", "ada@example.com")
        .assert_json_path("default_store.included", true);

    app.post("/api/logout").token(&token).await.assert_no_content();
    app.get("/api/user").token(&token).await.assert_status(401);
}

#[laravel::test(app = kasway)]
async fn api_keys_show_their_secret_once(app: Application) -> laravel::Result<()> {
    let token = guards::issue_token(&User::factory().create().await?).await?;
    let stranger = guards::issue_token(&User::factory().create().await?).await?;

    let created = app
        .post("/api/api-keys")
        .token(&token)
        .json(json!({ "name": "CI", "scopes": ["payments:read"] }))
        .await;
    created.assert_created();
    let secret = created.json()["plain_text"].as_str().unwrap().to_owned();
    let url = format!("/api/api-keys/{}", created.json()["id"]);

    app.get("/api/api-keys")
        .token(&token)
        .await
        .assert_json_count_at("data", 1)
        .assert_dont_see(&secret);
    app.get(&url).token(&stranger).await.assert_not_found();

    let rotated = app.post(format!("{url}/rotation")).token(&token).await;
    rotated.assert_created();
    assert_ne!(rotated.json()["plain_text"], secret);

    app.delete(&url).token(&token).await.assert_no_content();
    app.get(&url)
        .token(&token)
        .await
        .assert_json_path_where("revoked_at", |at: Option<String>| at.is_some());

    Ok(())
}

#[laravel::test(app = kasway)]
async fn a_store_must_take_payments_to_become_the_default(app: Application) -> laravel::Result<()> {
    let (store, token) = support::store().await?;
    let user = store.user().first_or_fail().await?;
    let unpaid = create!(Store::factory() { user: &user, included: false }).await?;

    let choose = |store: &Store| {
        app.put("/api/default-store")
            .token(&token)
            .json(json!({ "store": store.public_id }))
    };

    choose(&unpaid).await.assert_status(402);
    choose(&store).await.assert_ok();
    app.get("/api/user")
        .token(&token)
        .await
        .assert_json_path("default_store.public_id", &store.public_id);

    Ok(())
}

#[laravel::test(app = kasway)]
async fn merchants_choose_how_many_confirmations_they_wait_for(app: Application) -> laravel::Result<()> {
    let token = guards::issue_token(&User::factory().create().await?).await?;
    let url = "/api/confirmation-policy";

    app.get(url)
        .token(&token)
        .await
        .assert_json_path("default_confirmations", 10);
    app.put(url)
        .token(&token)
        .json(json!({ "default_confirmations": 3 }))
        .await
        .assert_invalid(&["default_confirmations"]);
    app.put(url)
        .token(&token)
        .json(json!({ "default_confirmations": 30 }))
        .await
        .assert_ok();
    app.get(url)
        .token(&token)
        .await
        .assert_json_path("default_confirmations", 30);

    Ok(())
}

#[laravel::test(app = kasway)]
async fn api_keys_authenticate_via_bearer_and_api_key_headers(app: Application) -> laravel::Result<()> {
    let (store, token) = support::store().await?;
    let invoices_url = format!("/api/stores/{}/invoices", store.public_id);

    let created = app
        .post("/api/api-keys")
        .token(&token)
        .json(json!({ "name": "Server", "scopes": ["commerce:invoices:read"] }))
        .await;
    created.assert_created();
    let key_id = created.json()["id"].as_u64().unwrap();
    let secret = created.json()["plain_text"].as_str().unwrap().to_owned();

    // Authorization: Bearer ksw_*
    app.get(&invoices_url).token(&secret).await.assert_ok();

    // X-API-Key: ksw_*
    app.get(&invoices_url).header("X-API-Key", &secret).await.assert_ok();

    // X-Kasway-Api-Key: ksw_*
    app.get(&invoices_url)
        .header("X-Kasway-Api-Key", &secret)
        .await
        .assert_ok();

    // Unknown ksw_* fails closed
    app.get(&invoices_url)
        .token("ksw_nonexistent_invalid_secret")
        .await
        .assert_status(401);

    // last_used_at is recorded after use
    app.get(format!("/api/api-keys/{key_id}"))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path_where("last_used_at", |at: Option<String>| at.is_some());

    // Revoking immediately rejects all headers
    app.delete(format!("/api/api-keys/{key_id}"))
        .token(&token)
        .await
        .assert_no_content();
    app.get(&invoices_url).token(&secret).await.assert_status(401);
    app.get(&invoices_url)
        .header("X-API-Key", &secret)
        .await
        .assert_status(401);
    app.get(&invoices_url)
        .header("X-Kasway-Api-Key", &secret)
        .await
        .assert_status(401);

    Ok(())
}
