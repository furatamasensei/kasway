use std::sync::atomic::Ordering;

use app::jobs::{CapturePayments, ExpireInvoices, ObservePayments};
use laravel::http::client;
use laravel::testing::prelude::*;

use crate::support::{self, FakeNode, KAS, address, customer, fund, kasway, merchant, sign};

#[laravel::test(app = kasway)]
async fn a_customer_pays_and_releases_the_escrow(app: Application) -> laravel::Result<()> {
    let node = FakeNode::swap_into(&app);
    let (store, token) = support::store().await?;
    let invoice = support::invoice(&app, &store, &token).await;
    let url = format!("/api/checkout/invoices/{invoice}");

    app.get(&url)
        .await
        .assert_ok()
        .assert_json_path("payment.state", "awaiting_payment")
        .assert_json_missing_path("payment_address");
    app.get(format!("{url}/intent"))
        .await
        .assert_json_path("amountSompi", (5 * KAS).to_string())
        .assert_json_path("signature.alg", "ed25519");
    app.get(format!("/api/explorer/invoices/{invoice}"))
        .await
        .assert_json_path("state", "not_observed");

    let tx_id = "a1".repeat(32);
    fund(&app, &node, &invoice, &tx_id).await;
    app.get(&url).await.assert_json_path("payment.state", "ready_to_settle");
    app.post(format!("{url}/payments"))
        .json(json!({ "tx_id": "ff".repeat(32) }))
        .await
        .assert_status(422)
        .assert_json_path("code", "KPR1_TX_ID_ALREADY_SUBMITTED");
    app.get(format!("/api/explorer/transactions/{tx_id}"))
        .await
        .assert_json_path("state", "verified_pending_settlement");

    let draft = app.post(format!("{url}/release-drafts")).await;
    draft.assert_ok();
    let signature = sign(&customer(), draft.json(), "covenant_sighash");
    let release = || {
        app.post(format!("{url}/releases"))
            .json(json!({ "customer_signature": signature }))
    };

    // A spend the chain refuses leaves the escrow funded, so it can be tried again.
    node.refuses.store(true, Ordering::Relaxed);
    release().await.assert_status(502);
    app.get(&url).await.assert_json_path("payment.state", "ready_to_settle");
    release().await.assert_ok();
    release().await.assert_status(409);

    app.get(&url)
        .await
        .assert_json_path("status", "paid")
        .assert_json_path("payment.next_action", "show_receipt");
    app.get(format!("/api/explorer/invoices/{invoice}/settlement-proof"))
        .await
        .assert_json_path("proof.self_verified", true)
        .assert_json_path("settlement.outcome", "settled");
    app.get(format!("/api/stores/{}/overview", store.public_id))
        .token(&token)
        .await
        .assert_json_path("paid_volume_30d", 5 * KAS);
    assert_eq!(node.submitted.lock().unwrap().len(), 1);

    Ok(())
}

#[laravel::test(app = kasway)]
async fn a_merchant_refunds_with_their_own_key(app: Application) -> laravel::Result<()> {
    let node = FakeNode::swap_into(&app);
    let (store, token) = support::store().await?;
    let invoice = support::invoice(&app, &store, &token).await;
    let url = format!("/api/checkout/invoices/{invoice}");
    fund(&app, &node, &invoice, &"a2".repeat(32)).await;

    let draft = app.post(format!("{url}/refund-drafts")).await;
    draft.assert_ok();
    app.post(format!("{url}/refunds"))
        .json(json!({
            "merchant_signature": sign(&merchant(), draft.json(), "covenant_sighash"),
            "fee_signature": sign(&merchant(), draft.json(), "fee_sighash"),
        }))
        .await
        .assert_ok();

    app.get(&url).await.assert_json_path("status", "refunded");

    Ok(())
}

#[laravel::test(app = kasway)]
async fn both_parties_can_split_the_escrow(app: Application) -> laravel::Result<()> {
    let node = FakeNode::swap_into(&app);
    let (store, token) = support::store().await?;
    let invoice = support::invoice(&app, &store, &token).await;
    let url = format!("/api/checkout/invoices/{invoice}");
    fund(&app, &node, &invoice, &"a3".repeat(32)).await;

    let agreement = |refund: i64| {
        json!({
            "split": [
                { "address": address(&merchant()), "amount": 3 * KAS },
                { "address": address(&customer()), "amount": refund },
            ],
            "fee_payer": "customer",
        })
    };

    app.post(format!("{url}/settlement-drafts"))
        .json(json!({ "agreement": agreement(KAS) }))
        .await
        .assert_status(422);

    let draft = app
        .post(format!("{url}/settlement-drafts"))
        .json(json!({ "agreement": agreement(2 * KAS) }))
        .await;
    draft.assert_ok();
    app.post(format!("{url}/settlements"))
        .json(json!({
            "agreement": agreement(2 * KAS),
            "signatures": {
                "customer_signature": sign(&customer(), draft.json(), "covenant_sighash"),
                "merchant_signature": sign(&merchant(), draft.json(), "covenant_sighash"),
                "fee_signature": sign(&customer(), draft.json(), "fee_sighash"),
            },
        }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test(app = kasway)]
async fn the_keeper_captures_after_the_dispute_window(app: Application) -> laravel::Result<()> {
    let node = FakeNode::swap_into(&app);
    let (store, token) = support::store().await?;
    let invoice = support::invoice(&app, &store, &token).await;
    let url = format!("/api/checkout/invoices/{invoice}");
    fund(&app, &node, &invoice, &"a4".repeat(32)).await;

    app.job(CapturePayments).await.assert_succeeded();
    app.get(&url).await.assert_json_path("status", "open");

    app.travel(31.minutes());
    app.job(CapturePayments).await.assert_succeeded();
    app.get(&url)
        .await
        .assert_json_path("status", "paid")
        .assert_json_path("payment_intent.covenant_state", "captured");

    Ok(())
}

#[laravel::test(app = kasway)]
async fn an_underpaid_escrow_fails_closed(app: Application) -> laravel::Result<()> {
    let node = FakeNode::swap_into(&app);
    let (store, token) = support::store().await?;
    let invoice = support::invoice(&app, &store, &token).await;
    let url = format!("/api/checkout/invoices/{invoice}");
    let tx_id = "a5".repeat(32);

    let receipt = app
        .post(format!("{url}/finalization"))
        .json(json!({ "refund_address": address(&customer()) }))
        .await;
    node.pay(receipt.json()["covenantAddress"].as_str().unwrap(), &tx_id, 5 * KAS - 1);
    app.post(format!("{url}/payments"))
        .json(json!({ "tx_id": tx_id }))
        .await
        .assert_ok();
    app.job(ObservePayments).await.assert_succeeded();

    app.get(&url)
        .await
        .assert_json_path("status", "open")
        .assert_json_path("payment.state", "mismatched");
    app.post(format!("{url}/release-drafts")).await.assert_status(409);
    app.assert_database_has("payment_anomalies", json!({ "reason": "covenant_underfunded" }))
        .await;

    Ok(())
}

#[laravel::test(app = kasway)]
async fn unpaid_invoices_expire(app: Application) -> laravel::Result<()> {
    let (store, token) = support::store().await?;
    let invoice = support::invoice(&app, &store, &token).await;
    let url = format!("/api/checkout/invoices/{invoice}");

    app.travel(16.minutes());
    app.job(ExpireInvoices).await.assert_succeeded();

    app.get(&url).await.assert_json_path("status", "expired");
    app.post(format!("{url}/finalization"))
        .json(json!({ "refund_address": address(&customer()) }))
        .await
        .assert_status(422)
        .assert_json_path("code", "KPR1_INVOICE_NOT_OPEN");

    Ok(())
}

#[laravel::test(app = kasway)]
async fn payment_links_create_invoices_until_they_are_disabled(app: Application) -> laravel::Result<()> {
    let (store, token) = support::store().await?;
    let links = format!("/api/stores/{}/payment-links", store.public_id);

    app.post(&links)
        .token(&token)
        .json(json!({ "title": "Tea", "amount": 0 }))
        .await
        .assert_invalid(&["amount"]);
    let link = app
        .post(&links)
        .token(&token)
        .json(json!({ "title": "Tea", "amount": 3 * KAS }))
        .await;
    link.assert_created();
    let id = link.json()["public_id"].as_str().unwrap().to_owned();
    let public = format!("/api/checkout/links/{id}");

    app.get(&public)
        .await
        .assert_ok()
        .assert_json_path("store.name", &store.name);
    app.post(format!("{public}/invoices"))
        .await
        .assert_created()
        .assert_json_path("total_amount", 3 * KAS)
        .assert_json_path("metadata.payment_link", &id);
    app.get(format!("{links}?search=tea&sort=title"))
        .token(&token)
        .await
        .assert_json_count_at("data", 1);
    app.get(format!(
        "/api/stores/{}/invoices?from_payment_link=true",
        store.public_id
    ))
    .token(&token)
    .await
    .assert_json_count_at("data", 1);

    app.put(format!("{links}/{id}"))
        .token(&token)
        .json(json!({ "status": "disabled" }))
        .await
        .assert_ok();
    app.get(&public).await.assert_status(410);

    Ok(())
}

#[laravel::test(app = kasway)]
async fn wallets_can_look_up_networks_keys_and_prices(app: Application) {
    let _http = client::fake().with("api.coingecko.com/*", json!({ "kaspa": { "usd": 0.1 } }));

    app.get("/api/networks").await.assert_json_path("0.network", "tn10");
    app.get("/api/networks/mars").await.assert_not_found();
    app.get("/api/signing-keys").await.assert_json_path("0.alg", "ed25519");
    app.get("/api/price").await.assert_json_path("kaspa.usd", 0.1);
    app.get("/api/internal/indexer-checkpoints").await.assert_status(401);
    app.get("/api/internal/indexer-checkpoints")
        .token("internal-token")
        .await
        .assert_ok();
}
