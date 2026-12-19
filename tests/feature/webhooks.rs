use laravel::http::client;
use laravel::testing::prelude::*;

use crate::support::{self, kasway};

#[laravel::test(app = kasway)]
async fn events_reach_subscribed_endpoints_and_can_be_replayed(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let (store, token) = support::store().await?;
    let url = format!("/api/stores/{}", store.public_id);
    let endpoints = format!("{url}/webhook-endpoints");

    app.post(&endpoints)
        .token(&token)
        .json(json!({ "url": "https://10.0.0.1/hook", "events": ["invoice.created"] }))
        .await
        .assert_invalid(&["url"]);
    let endpoint = app
        .post(&endpoints)
        .token(&token)
        .json(json!({ "url": "https://1.1.1.1/hook", "events": ["invoice.created"] }))
        .await;
    endpoint
        .assert_created()
        .assert_json_path_where("secret", |secret: String| secret.starts_with("whsec_"));
    let endpoint = format!("{endpoints}/{}", endpoint.json()["id"]);

    support::invoice(&app, &store, &token).await;
    http.assert_sent_count(1);

    let deliveries = format!("{url}/webhook-deliveries");
    let list = app
        .get(format!("{deliveries}?event_type=invoice.created"))
        .token(&token)
        .await;
    list.assert_json_path("total", 1)
        .assert_json_path("data.0.status", "succeeded");
    let delivery = format!("{deliveries}/{}", list.json()["data"][0]["id"]);
    app.get(&delivery)
        .token(&token)
        .await
        .assert_json_path("webhook_event.resource_type", "invoice");
    app.post(format!("{delivery}/replays"))
        .token(&token)
        .await
        .assert_accepted()
        .assert_json_path("is_replay", true);

    let events = app.get(format!("{url}/webhook-events")).token(&token).await;
    let event = format!("{url}/webhook-events/{}", events.json()["data"][0]["id"]);
    app.post(format!("{event}/replays"))
        .token(&token)
        .await
        .assert_accepted()
        .assert_json_count(1);
    app.get(&event)
        .token(&token)
        .await
        .assert_json_count_at("deliveries", 3);

    let test = |event_type: &str| {
        app.post(format!("{endpoint}/test-events"))
            .token(&token)
            .json(json!({ "event_type": event_type }))
    };
    test("invoice.paid").await.assert_status(422);
    test("invoice.created").await.assert_accepted();
    app.put(&endpoint)
        .token(&token)
        .json(json!({ "paused": true }))
        .await
        .assert_ok();
    test("invoice.created").await.assert_status(422);

    app.post(format!("{endpoint}/secret"))
        .token(&token)
        .await
        .assert_created();
    app.get(&endpoint)
        .token(&token)
        .await
        .assert_json_count_at("deliveries", 4)
        .assert_dont_see("whsec_");

    // Deliveries hang off their event, so they need the same ownership check.
    let (other, stranger) = support::store().await?;
    let id = list.json()["data"][0]["id"].clone();
    app.get(&delivery).token(&stranger).await.assert_not_found();
    app.get(format!("/api/stores/{}/webhook-deliveries/{id}", other.public_id))
        .token(&stranger)
        .await
        .assert_not_found();
    app.delete(&endpoint).token(&token).await.assert_no_content();

    Ok(())
}
