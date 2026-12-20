use app::http::guards;
use app::models::{OAuthAuthorizationCode, OAuthClient, Store, User, WebhookEndpoint};
use app::support::canonical;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use sha2::{Digest, Sha256};
use url::Url;

use crate::support::kasway;

fn pkce_pair(verifier: &str) -> (String, String) {
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    (verifier.to_owned(), challenge)
}

fn query_param(raw_url: &str, key: &str) -> Option<String> {
    Url::parse(raw_url)
        .ok()?
        .query_pairs()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.into_owned())
}

async fn create_client(app: &Application, owner_token: &str, redirect_uri: &str) -> String {
    let res = app
        .post("/api/oauth-clients")
        .token(owner_token)
        .json(json!({
            "name": "Kasway POS",
            "redirect_uris": [redirect_uri],
        }))
        .await;
    res.assert_created();
    res.json()["client_id"].as_str().unwrap().to_owned()
}

#[laravel::test(app = kasway)]
async fn oauth_clients_crud_is_owner_scoped(app: Application) -> laravel::Result<()> {
    let owner = guards::issue_token(&User::factory().create().await?).await?;
    let stranger = guards::issue_token(&User::factory().create().await?).await?;

    // Rejects wildcard and insecure non-loopback URIs.
    app.post("/api/oauth-clients")
        .token(&owner)
        .json(json!({ "name": "Bad", "redirect_uris": ["https://*.example.com/cb"] }))
        .await
        .assert_invalid(&["redirect_uris"]);

    app.post("/api/oauth-clients")
        .token(&owner)
        .json(json!({ "name": "Bad", "redirect_uris": ["http://example.com/cb"] }))
        .await
        .assert_invalid(&["redirect_uris"]);

    let client_id = create_client(&app, &owner, "https://pos.example.com/oauth/callback").await;
    let url = format!("/api/oauth-clients/{client_id}");

    app.get("/api/oauth-clients")
        .token(&owner)
        .await
        .assert_ok()
        .assert_json_count(1);
    app.get(&url).token(&stranger).await.assert_not_found();

    app.put(&url)
        .token(&owner)
        .json(json!({ "name": "Kasway POS v2" }))
        .await
        .assert_ok()
        .assert_json_path("name", "Kasway POS v2");

    app.delete(&url).token(&owner).await.assert_no_content();
    app.get(&url)
        .token(&owner)
        .await
        .assert_ok()
        .assert_json_path_where("revoked_at", |at: Option<String>| at.is_some());

    Ok(())
}

#[laravel::test(app = kasway)]
async fn oauth_connect_pkce_happy_path_with_optional_webhook(app: Application) -> laravel::Result<()> {
    let partner_token = guards::issue_token(&User::factory().create().await?).await?;
    let redirect_uri = "https://pos.example.com/oauth/callback";
    let client_id = create_client(&app, &partner_token, redirect_uri).await;

    let merchant = User::factory().create().await?;
    let merchant_token = guards::issue_token(&merchant).await?;
    let store = create!(Store::factory() { user: &merchant }).await?;

    let (verifier, challenge) = pkce_pair("a-very-long-pkce-code-verifier-value-1234567890");
    let authorize = app
        .post("/api/oauth/authorize")
        .token(&merchant_token)
        .json(json!({
            "client_id": client_id,
            "redirect_uri": redirect_uri,
            "code_challenge": challenge,
            "code_challenge_method": "S256",
            "store_id": store.public_id,
            "scopes": ["commerce:invoices:read", "commerce:invoices:write"],
            "state": "xyz-state",
            "webhook_url": "http://127.0.0.1:9000/webhooks/kasway",
        }))
        .await;
    authorize.assert_ok();

    let returned_redirect = authorize.json()["redirect_url"].as_str().unwrap().to_owned();
    assert_eq!(query_param(&returned_redirect, "state").as_deref(), Some("xyz-state"));
    let code = query_param(&returned_redirect, "code").unwrap();

    // Token exchange works without Turnstile.
    let token_res = app
        .post("/api/oauth/token")
        .json(json!({
            "grant_type": "authorization_code",
            "code": code,
            "client_id": client_id,
            "redirect_uri": redirect_uri,
            "code_verifier": verifier,
        }))
        .await;
    token_res
        .assert_ok()
        .assert_json_path("token_type", "bearer")
        .assert_json_path("store_id", &store.public_id)
        .assert_json_path("scope", "commerce:invoices:read commerce:invoices:write");

    let access_token = token_res.json()["access_token"].as_str().unwrap().to_owned();
    assert!(access_token.starts_with("kwt_"));
    let webhook_secret = token_res.json()["webhook_secret"].as_str().unwrap().to_owned();
    assert!(webhook_secret.starts_with("whsec_"));

    let endpoint = WebhookEndpoint::query()
        .filter(WebhookEndpoint::store_id.eq(store.id))
        .first()
        .await?
        .expect("webhook endpoint created");
    assert_eq!(endpoint.url, "http://127.0.0.1:9000/webhooks/kasway");

    // Reusing the same code fails.
    app.post("/api/oauth/token")
        .json(json!({
            "grant_type": "authorization_code",
            "code": code,
            "client_id": client_id,
            "redirect_uri": redirect_uri,
            "code_verifier": verifier,
        }))
        .await
        .assert_status(400);

    // Store-scoped token works on its bound store.
    app.get(format!("/api/stores/{}", store.public_id))
        .token(&access_token)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test(app = kasway)]
async fn oauth_connect_rejects_bad_pkce_redirect_expired_and_revoked(app: Application) -> laravel::Result<()> {
    let partner_token = guards::issue_token(&User::factory().create().await?).await?;
    let redirect_uri = "https://pos.example.com/oauth/callback";
    let client_id = create_client(&app, &partner_token, redirect_uri).await;

    let merchant = User::factory().create().await?;
    let merchant_token = guards::issue_token(&merchant).await?;
    let store = create!(Store::factory() { user: &merchant }).await?;
    let (verifier, challenge) = pkce_pair("another-long-pkce-code-verifier-value-1234567890");

    // Plain PKCE rejected.
    app.post("/api/oauth/authorize")
        .token(&merchant_token)
        .json(json!({
            "client_id": client_id,
            "redirect_uri": redirect_uri,
            "code_challenge": challenge,
            "code_challenge_method": "plain",
            "store_id": store.public_id,
        }))
        .await
        .assert_invalid(&["code_challenge_method"]);

    // Redirect URI mismatch rejected.
    app.post("/api/oauth/authorize")
        .token(&merchant_token)
        .json(json!({
            "client_id": client_id,
            "redirect_uri": "https://evil.example.com/callback",
            "code_challenge": challenge,
            "code_challenge_method": "S256",
            "store_id": store.public_id,
        }))
        .await
        .assert_invalid(&["redirect_uri"]);

    let auth_res = app
        .post("/api/oauth/authorize")
        .token(&merchant_token)
        .json(json!({
            "client_id": client_id,
            "redirect_uri": redirect_uri,
            "code_challenge": challenge,
            "code_challenge_method": "S256",
            "store_id": store.public_id,
        }))
        .await;
    auth_res.assert_ok();
    let code = query_param(auth_res.json()["redirect_url"].as_str().unwrap(), "code").unwrap();

    // Wrong verifier fails.
    app.post("/api/oauth/token")
        .json(json!({
            "grant_type": "authorization_code",
            "code": code,
            "client_id": client_id,
            "redirect_uri": redirect_uri,
            "code_verifier": "wrong-verifier-that-is-still-long-enough-1234567890",
        }))
        .await
        .assert_status(400);

    // Expire the code.
    let mut stored = OAuthAuthorizationCode::query()
        .filter(OAuthAuthorizationCode::code_hash.eq(canonical::sha256(&code)))
        .first()
        .await?
        .unwrap();
    update!(stored {
        expires_at: laravel::now().minus(1.minutes())
    })
    .await?;

    app.post("/api/oauth/token")
        .json(json!({
            "grant_type": "authorization_code",
            "code": code,
            "client_id": client_id,
            "redirect_uri": redirect_uri,
            "code_verifier": verifier,
        }))
        .await
        .assert_status(400);

    // Issue a fresh code, then revoke client before exchange.
    let auth_res2 = app
        .post("/api/oauth/authorize")
        .token(&merchant_token)
        .json(json!({
            "client_id": client_id,
            "redirect_uri": redirect_uri,
            "code_challenge": challenge,
            "code_challenge_method": "S256",
            "store_id": store.public_id,
        }))
        .await;
    let code2 = query_param(auth_res2.json()["redirect_url"].as_str().unwrap(), "code").unwrap();

    app.delete(format!("/api/oauth-clients/{client_id}"))
        .token(&partner_token)
        .await
        .assert_no_content();

    app.post("/api/oauth/token")
        .json(json!({
            "grant_type": "authorization_code",
            "code": code2,
            "client_id": client_id,
            "redirect_uri": redirect_uri,
            "code_verifier": verifier,
        }))
        .await
        .assert_status(400);

    Ok(())
}

#[laravel::test(app = kasway)]
async fn store_scoped_token_is_isolated_and_blocked_from_management_routes(app: Application) -> laravel::Result<()> {
    let partner_token = guards::issue_token(&User::factory().create().await?).await?;
    let redirect_uri = "https://pos.example.com/oauth/callback";
    let client_id = create_client(&app, &partner_token, redirect_uri).await;
    let client = OAuthClient::query()
        .filter(OAuthClient::client_id.eq(&client_id))
        .first()
        .await?
        .unwrap();

    let merchant = User::factory().create().await?;
    let store_a = create!(Store::factory() { user: &merchant }).await?;
    let store_b = create!(Store::factory() { user: &merchant }).await?;

    let scoped = guards::issue_store_token(&merchant, &store_a, &client, vec![]).await?;

    // Can access store_a, cannot access store_b (even though same user owns both).
    app.get(format!("/api/stores/{}", store_a.public_id))
        .token(&scoped)
        .await
        .assert_ok();
    app.get(format!("/api/stores/{}/invoices", store_b.public_id))
        .token(&scoped)
        .await
        .assert_not_found();

    // GET /api/stores returns only store_a.
    app.get("/api/stores")
        .token(&scoped)
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("[0].public_id", &store_a.public_id);

    // Blocked from user-wide management routes.
    app.get("/api/api-keys").token(&scoped).await.assert_status(403);
    app.get("/api/oauth-clients").token(&scoped).await.assert_status(403);
    app.post("/api/stores")
        .token(&scoped)
        .json(json!({ "name": "Nope", "slug": "nope" }))
        .await
        .assert_status(403);
    app.get("/api/admin/overview").token(&scoped).await.assert_status(403);

    Ok(())
}
