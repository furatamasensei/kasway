use app::http::guards;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{self, FakeNode, KAS, customer, fund, kasway, key, sign};

#[laravel::test(app = kasway)]
async fn admins_see_every_merchant(app: Application) -> laravel::Result<()> {
    let node = FakeNode::swap_into(&app);
    let admin = create!(User::factory() { email: "admin@example.com" }).await?;
    let admin = guards::issue_token(&admin).await?;
    let (store, token) = support::store().await?;
    let owner = store.user().first_or_fail().await?;
    let invoice = support::invoice(&app, &store, &token).await;
    support::store().await?;

    fund(&app, &node, &invoice, &"b1".repeat(32)).await;
    let checkout = format!("/api/checkout/invoices/{invoice}");
    let draft = app.post(format!("{checkout}/release-drafts")).await;
    app.post(format!("{checkout}/releases"))
        .json(json!({ "customer_signature": sign(&customer(), draft.json(), "covenant_sighash") }))
        .await
        .assert_ok();

    app.get("/api/admin/overview").token(&token).await.assert_forbidden();

    let get = |path: String| app.get(format!("/api/admin/{path}")).token(&admin);
    get("overview".into())
        .await
        .assert_json_path("paid_volume_30d", 5 * KAS)
        .assert_json_path("stores", 2);

    for list in ["merchants", "stores"] {
        get(format!("{list}?sort=paid_volume"))
            .await
            .assert_json_path("data.0.paid_volume", 5 * KAS);
        get(format!("{list}?sort=paid_volume&ascending=true"))
            .await
            .assert_json_path("data.0.paid_volume", 0);
    }

    get(format!("merchants?search={}", owner.email))
        .await
        .assert_json_path("total", 1);
    get(format!("merchants/{}", owner.id))
        .await
        .assert_json_path("stores.0.invoice_count", 1);
    get(format!("stores?merchant={}", owner.id))
        .await
        .assert_json_path("total", 1);
    get(format!("stores/{}", store.public_id))
        .await
        .assert_json_path("setup.payout_configured", true);
    get(format!(
        "invoices?merchant={}&store={}&search={}",
        owner.id, store.public_id, owner.email
    ))
    .await
    .assert_json_path("data.0.public_id", &invoice);
    get(format!("invoices/{invoice}"))
        .await
        .assert_json_path("store.user.email", &owner.email);
    get("disputes?sort=due&search=x".into())
        .await
        .assert_json_path("total", 0);

    Ok(())
}

#[laravel::test(app = kasway)]
async fn arbiters_can_refund_an_escrow(app: Application) -> laravel::Result<()> {
    let node = FakeNode::swap_into(&app);
    let (store, token) = support::store().await?;
    let invoice = support::invoice(&app, &store, &token).await;
    fund(&app, &node, &invoice, &"b2".repeat(32)).await;

    let url = format!("/api/internal/invoices/{invoice}");
    let draft = app.post(format!("{url}/refund-drafts")).token("internal-token").await;
    draft.assert_ok();
    let refund = |index: u32| {
        app.post(format!("{url}/refunds")).token("internal-token").json(json!({
            "signatures": [{ "index": index, "signature": sign(&key(9), draft.json(), "covenant_sighash") }],
            "fee_signature": sign(&customer(), draft.json(), "fee_sighash"),
        }))
    };

    refund(5).await.assert_status(422);
    refund(0).await.assert_ok();
    app.get(format!("/api/checkout/invoices/{invoice}"))
        .await
        .assert_json_path("status", "refunded");

    Ok(())
}
