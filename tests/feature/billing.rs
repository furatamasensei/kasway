use app::jobs::{BillSubscriptions, ExpireInvoices};
use laravel::testing::prelude::*;

use crate::support::{self, KAS, kasway};

#[laravel::test(app = kasway)]
async fn subscriptions_bill_every_period_until_cancelled(app: Application) -> laravel::Result<()> {
    let (store, token) = support::store().await?;
    let url = format!("/api/stores/{}", store.public_id);

    let plan = app
        .post(format!("{url}/subscription-plans"))
        .token(&token)
        .json(json!({ "name": "Monthly", "amount": 4 * KAS, "interval_unit": "month", "interval_count": 1 }))
        .await;
    plan.assert_created()
        .assert_json_path("invoice_expires_in_seconds", 900);
    let plan = plan.json()["public_id"].clone();

    let subscribe = |body| app.post(format!("{url}/subscriptions")).token(&token).json(body);
    subscribe(json!({ "plan": plan })).await.assert_invalid(&["customer"]);
    let subscription = subscribe(json!({ "plan": plan, "new_customer": { "email": "c@example.com" } })).await;
    subscription
        .assert_created()
        .assert_json_path("customer.email", "c@example.com");
    let id = subscription.json()["public_id"].as_str().unwrap().to_owned();
    let subscription = format!("{url}/subscriptions/{id}");

    app.job(BillSubscriptions).await.assert_succeeded();
    app.get(format!("/api/checkout/subscriptions/{id}"))
        .await
        .assert_json_path("auto_renew_authority", "wallet_local")
        .assert_json_path("current_invoice.total_amount", 4 * KAS);
    app.get(format!("/api/checkout/subscriptions/{id}/intent"))
        .await
        .assert_json_path("paymentType", "subscription")
        .assert_json_path("subscription.publicId", &id);

    // Retrying is only for a period whose invoice expired.
    app.post(format!("{subscription}/invoices"))
        .token(&token)
        .await
        .assert_status(422);
    app.travel(16.minutes());
    app.job(ExpireInvoices).await.assert_succeeded();
    app.get(&subscription)
        .token(&token)
        .await
        .assert_json_path("cycles.0.status", "past_due");
    app.post(format!("{subscription}/invoices"))
        .token(&token)
        .await
        .assert_created();
    app.get(format!("{subscription}/invoices"))
        .token(&token)
        .await
        .assert_json_path("total", 2);

    let set = |status: &str| app.put(&subscription).token(&token).json(json!({ "status": status }));
    set("paused").await.assert_json_path("status", "paused");
    set("active").await.assert_json_path("status", "active");
    set("past_due").await.assert_invalid(&["status"]);

    app.delete(format!("/api/checkout/subscriptions/{id}"))
        .await
        .assert_no_content();
    app.travel(40.days());
    app.job(BillSubscriptions).await.assert_succeeded();
    app.get(format!("{subscription}/invoices"))
        .token(&token)
        .await
        .assert_json_path("total", 2);

    Ok(())
}

#[laravel::test(app = kasway)]
async fn archived_plans_accept_nobody_and_no_changes(app: Application) -> laravel::Result<()> {
    let (store, token) = support::store().await?;
    let plans = format!("/api/stores/{}/subscription-plans", store.public_id);
    let plan = app
        .post(&plans)
        .token(&token)
        .json(json!({ "name": "Weekly", "amount": 4 * KAS, "interval_unit": "week", "interval_count": 1 }))
        .await;
    let id = plan.json()["public_id"].as_str().unwrap().to_owned();
    let url = format!("{plans}/{id}");

    app.put(&url)
        .token(&token)
        .json(json!({ "name": "Every week" }))
        .await
        .assert_json_path("amount", 4 * KAS);
    app.delete(&url).token(&token).await.assert_no_content();
    app.put(&url)
        .token(&token)
        .json(json!({ "name": "Again" }))
        .await
        .assert_status(422);
    app.get(format!("{plans}?status=archived"))
        .token(&token)
        .await
        .assert_json_path("total", 1);
    app.post(format!("/api/stores/{}/subscriptions", store.public_id))
        .token(&token)
        .json(json!({ "plan": id, "new_customer": { "name": "Ann" } }))
        .await
        .assert_invalid(&["plan"]);

    let customers = format!("/api/stores/{}/subscription-customers", store.public_id);
    let customer = app
        .post(&customers)
        .token(&token)
        .json(json!({ "name": "Bob", "external_id": "7" }))
        .await;
    let customer = format!("{customers}/{}", customer.json()["public_id"].as_str().unwrap());
    app.put(&customer)
        .token(&token)
        .json(json!({ "name": null }))
        .await
        .assert_json_path("external_id", "7");
    app.get(&customers)
        .token(&token)
        .await
        .assert_json_path("data.0.name", json!(null));

    Ok(())
}
