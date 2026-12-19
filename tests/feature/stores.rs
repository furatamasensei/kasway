use app::http::guards;
use app::models::User;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

use crate::support::{self, KAS, address, kasway, key, merchant};

#[laravel::test(app = kasway)]
async fn nobody_can_reach_another_merchants_store(app: Application) -> laravel::Result<()> {
    let (store, token) = support::store().await?;
    let (other, other_token) = support::store().await?;
    let invoice = support::invoice(&app, &store, &token).await;
    let url = format!("/api/stores/{}", store.public_id);

    for path in [
        "",
        "/overview",
        "/setup",
        "/invoices",
        "/webhook-endpoints",
        "/subscriptions",
    ] {
        app.get(format!("{url}{path}")).await.assert_status(401);
        app.get(format!("{url}{path}"))
            .token(&other_token)
            .await
            .assert_not_found();
        app.get(format!("{url}{path}")).token(&token).await.assert_ok();
    }

    // Owning a store doesn't help with an invoice from another one.
    app.get(format!("/api/stores/{}/invoices/{invoice}", other.public_id))
        .token(&other_token)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = kasway)]
async fn slugs_are_unique_per_merchant(app: Application) -> laravel::Result<()> {
    let ada = guards::issue_token(&User::factory().create().await?).await?;
    let bob = guards::issue_token(&User::factory().create().await?).await?;
    let create = |token: &str| {
        app.post("/api/stores")
            .token(token)
            .json(json!({ "name": "Shop", "slug": "shop" }))
    };

    let store = create(&ada).await;
    store.assert_created().assert_json_path("status", "disabled");
    create(&ada).await.assert_invalid(&["slug"]);
    create(&bob).await.assert_created();

    let url = format!("/api/stores/{}", store.json()["public_id"].as_str().unwrap());
    app.put(&url)
        .token(&ada)
        .json(json!({ "name": "Renamed", "slug": "shop" }))
        .await
        .assert_ok()
        .assert_json_path("name", "Renamed");

    // A new store can't take payments before it has a plan.
    app.post(format!("{url}/invoices"))
        .token(&ada)
        .json(json!({ "items": [{ "name": "Widget", "quantity": 1, "unit_amount": 5 * KAS }] }))
        .await
        .assert_status(402)
        .assert_json_path("code", "KPR1_STORE_ENTITLEMENT_REQUIRED");

    Ok(())
}

#[laravel::test(app = kasway)]
async fn setups_are_checked_and_can_be_copied(app: Application) -> laravel::Result<()> {
    let token = guards::issue_token(&User::factory().create().await?).await?;
    let mut stores = Vec::new();

    for slug in ["first", "second"] {
        let store = app
            .post("/api/stores")
            .token(&token)
            .json(json!({ "name": slug, "slug": slug }))
            .await;
        stores.push(store.json()["public_id"].as_str().unwrap().to_owned());
    }

    let setup = format!("/api/stores/{}/setup", stores[0]);
    let put = |body| app.put(&setup).token(&token).json(body);

    app.get(&setup).token(&token).await.assert_not_found();
    put(json!({ "redirect_url": "https://example.com" }))
        .await
        .assert_invalid(&["main_address"]);
    put(json!({ "main_address": "bitcoin:nope" }))
        .await
        .assert_invalid(&["main_address"]);
    app.get(&setup).token(&token).await.assert_not_found();

    let main = address(&merchant());
    put(json!({ "main_address": main, "tax_enabled": true }))
        .await
        .assert_status(422);
    let saved = put(json!({
        "main_address": main,
        "tax_enabled": true,
        "tax_address": address(&key(6)),
        "tax_percentage": 11.5,
        "redirect_url": "https://example.com/thanks",
    }))
    .await;
    saved
        .assert_ok()
        .assert_json_path_where("config_commitment", |hash: String| hash.len() == 64);

    app.post(format!("/api/stores/{}/setup/import", stores[1]))
        .token(&token)
        .json(json!({ "from": stores[0], "sections": ["payout", "tax"] }))
        .await
        .assert_ok()
        .assert_json_path("config_commitment", &saved.json()["config_commitment"])
        .assert_json_path("redirect_url", json!(null));
    app.get("/api/user")
        .token(&token)
        .await
        .assert_json_path("onboarded", true);

    Ok(())
}

#[laravel::test(app = kasway)]
async fn stores_list_and_filter_their_invoices(app: Application) -> laravel::Result<()> {
    let (store, token) = support::store().await?;
    let url = format!("/api/stores/{}/invoices", store.public_id);
    let create = |body| app.post(&url).token(&token).json(body);
    let item = |name: &str, amount: i64| json!([{ "name": name, "quantity": 2, "unit_amount": amount }]);

    create(json!({ "external_id": "a", "items": item("Cheap tea", 2 * KAS) }))
        .await
        .assert_created();
    create(json!({ "external_id": "b", "items": item("Fine coffee", 9 * KAS) }))
        .await
        .assert_created();
    create(json!({ "external_id": "b", "items": item("Tea", 2 * KAS) }))
        .await
        .assert_invalid(&["external_id"]);
    create(json!({ "items": [] })).await.assert_invalid(&["items"]);

    app.get(format!("{url}?sort=amount&ascending=true"))
        .token(&token)
        .await
        .assert_json_path("data.0.external_id", "a")
        .assert_json_path("total", 2);
    app.get(format!("{url}?search=COFFEE"))
        .token(&token)
        .await
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.total_amount", 18 * KAS);
    app.get(format!("{url}?status=paid"))
        .token(&token)
        .await
        .assert_json_count_at("data", 0);

    let list = app.get(&url).token(&token).await;
    let invoice = format!("{url}/{}", list.json()["data"][0]["public_id"].as_str().unwrap());
    app.delete(&invoice).token(&token).await.assert_no_content();
    app.get(&invoice)
        .token(&token)
        .await
        .assert_json_path("status", "cancelled")
        .assert_json_path("payment.state", "cancelled");
    app.delete(&invoice).token(&token).await.assert_status(422);

    Ok(())
}

#[laravel::test(app = kasway)]
async fn stores_choose_where_they_sell(app: Application) -> laravel::Result<()> {
    let (store, token) = support::store().await?;
    let url = format!("/api/stores/{}/regional-pricing", store.public_id);
    let put = |countries: &[&str]| {
        app.put(&url)
            .token(&token)
            .json(json!({ "fallback_policy": "allow_default_price", "sellable_countries": countries }))
    };

    put(&["XX"]).await.assert_invalid(&["sellable_countries"]);
    put(&["ID", "MY"]).await.assert_ok();
    app.get(&url)
        .token(&token)
        .await
        .assert_json_path("sellable_countries", json!(["ID", "MY"]));
    app.get("/api/countries").token(&token).await.assert_json_count(15);
    app.get("/api/currencies").token(&token).await.assert_ok();

    Ok(())
}

#[laravel::test(app = kasway)]
async fn media_is_stored_and_removed_with_its_file(app: Application) -> laravel::Result<()> {
    let files = storage::fake("public")?;
    let token = guards::issue_token(&User::factory().create().await?).await?;
    let stranger = guards::issue_token(&User::factory().create().await?).await?;

    let stored = app
        .post("/api/media")
        .token(&token)
        .attach("file", Attachment::fake_image("shop.png", 10, 10))
        .await;
    stored.assert_created().assert_json_path("kind", "image");
    let path = stored.json()["path"].as_str().unwrap().to_owned();
    let url = format!("/api/media/{}", stored.json()["id"]);

    files.assert_exists(&path).await;
    app.delete(&url).token(&stranger).await.assert_not_found();
    app.delete(&url).token(&token).await.assert_no_content();
    files.assert_missing(&path).await;

    Ok(())
}
