use app::jobs::ObservePayments;
use app::models::{
    IntentStatus, Invoice, InvoiceStatus, PaymentAnomaly, PaymentIntent, WebhookEvent, WebhookEventType,
};
use laravel::testing::prelude::*;

use crate::support::{self, FakeNode, KAS, address, customer, kasway};

#[laravel::test(app = kasway)]
async fn direct_split_invoice_settles_paid_in_one_tx_without_finalization(app: Application) -> laravel::Result<()> {
    let node = FakeNode::swap_into(&app);
    let (store, token) = support::store().await?;

    let created = app
        .post(format!("/api/stores/{}/invoices", store.public_id))
        .token(&token)
        .json(json!({
            "settlement_mode": "direct",
            "items": [{ "name": "Coffee", "quantity": 1, "unit_amount": 5 * KAS }],
        }))
        .await;
    created.assert_created().assert_json_path("settlement_mode", "direct");
    let invoice_id = created.json()["public_id"].as_str().unwrap().to_owned();
    let url = format!("/api/checkout/invoices/{invoice_id}");

    let intent = app.get(format!("{url}/intent")).await;
    intent
        .assert_ok()
        .assert_json_path("template.kind", "direct_split")
        .assert_json_path("template.status", "ready")
        .assert_json_path("settlement.mode", "direct")
        .assert_json_missing_path("refund");

    // Direct intents skip /finalization.
    app.post(format!("{url}/finalization"))
        .json(json!({ "refund_address": address(&customer()) }))
        .await
        .assert_status(409);

    let tx_id = "d1".repeat(32);
    let outputs = intent.json()["outputs"].as_array().unwrap().clone();
    for output in &outputs {
        let addr = output["address"].as_str().unwrap();
        let amount: i64 = output["amountSompi"].as_str().unwrap().parse().unwrap();
        node.pay(addr, &tx_id, amount);
    }

    app.post(format!("{url}/payments"))
        .json(json!({ "tx_id": tx_id }))
        .await
        .assert_ok()
        .assert_json_path("status", "submitted")
        .assert_json_path("settlement_mode", "direct");

    app.job(ObservePayments).await.assert_succeeded();

    app.get(&url)
        .await
        .assert_ok()
        .assert_json_path("status", "paid")
        .assert_json_path("payment.state", "paid")
        .assert_json_path("payment.next_action", "show_receipt")
        .assert_json_path("payment.terminal", true);

    let events = WebhookEvent::query()
        .filter(WebhookEvent::store_id.eq(store.id))
        .get()
        .await?;
    assert!(
        events
            .iter()
            .any(|e| e.event_type == WebhookEventType::PaymentConfirmed)
    );
    assert!(events.iter().any(|e| e.event_type == WebhookEventType::InvoicePaid));

    Ok(())
}

#[laravel::test(app = kasway)]
async fn direct_split_invoice_fails_closed_when_fee_output_missing(app: Application) -> laravel::Result<()> {
    let node = FakeNode::swap_into(&app);
    let (store, token) = support::store().await?;

    let created = app
        .post(format!("/api/stores/{}/invoices", store.public_id))
        .token(&token)
        .json(json!({
            "settlement_mode": "direct",
            "items": [{ "name": "Pastry", "quantity": 1, "unit_amount": 5 * KAS }],
        }))
        .await;
    created.assert_created();
    let invoice_id = created.json()["public_id"].as_str().unwrap().to_owned();
    let url = format!("/api/checkout/invoices/{invoice_id}");

    let intent = app.get(format!("{url}/intent")).await;
    let body = intent.json();
    let first = &body["outputs"].as_array().unwrap()[0];
    let tx_id = "d2".repeat(32);
    node.pay(
        first["address"].as_str().unwrap(),
        &tx_id,
        first["amountSompi"].as_str().unwrap().parse().unwrap(),
    );

    app.post(format!("{url}/payments"))
        .json(json!({ "tx_id": tx_id }))
        .await
        .assert_ok();

    app.job(ObservePayments).await.assert_succeeded();

    let invoice = Invoice::query()
        .filter(Invoice::public_id.eq(&invoice_id))
        .first()
        .await?
        .unwrap();
    assert_eq!(invoice.status, InvoiceStatus::Open);

    let stored = PaymentIntent::query()
        .filter(PaymentIntent::invoice_id.eq(invoice.id))
        .first()
        .await?
        .unwrap();
    assert_eq!(stored.status, IntentStatus::Failed);
    assert_eq!(stored.failure_reason.as_deref(), Some("direct_outputs_mismatch"));

    let anomaly = PaymentAnomaly::query()
        .filter(PaymentAnomaly::payment_intent_id.eq(stored.id))
        .first()
        .await?;
    assert!(anomaly.is_some());

    Ok(())
}

#[laravel::test(app = kasway)]
async fn direct_split_does_not_fail_on_partial_zero_conf_view(app: Application) -> laravel::Result<()> {
    let node = FakeNode::swap_into(&app);
    let (store, token) = support::store().await?;

    let created = app
        .post(format!("/api/stores/{}/invoices", store.public_id))
        .token(&token)
        .json(json!({
            "settlement_mode": "direct",
            "items": [{ "name": "Tea", "quantity": 1, "unit_amount": 5 * KAS }],
        }))
        .await;
    created.assert_created();
    let invoice_id = created.json()["public_id"].as_str().unwrap().to_owned();
    let url = format!("/api/checkout/invoices/{invoice_id}");

    let intent = app.get(format!("{url}/intent")).await;
    let outputs = intent.json()["outputs"].as_array().unwrap().clone();
    let tx_id = "d3".repeat(32);

    // Simulate node indexing only the first output at 0 confirmations (DAA 2_000 == clock).
    node.pay_at_daa(
        outputs[0]["address"].as_str().unwrap(),
        &tx_id,
        outputs[0]["amountSompi"].as_str().unwrap().parse().unwrap(),
        Some(2_000),
    );

    app.post(format!("{url}/payments"))
        .json(json!({ "tx_id": tx_id }))
        .await
        .assert_ok();

    app.job(ObservePayments).await.assert_succeeded();

    // Must remain open/awaiting_funding instead of prematurely failing.
    let mid_invoice = Invoice::query()
        .filter(Invoice::public_id.eq(&invoice_id))
        .first()
        .await?
        .unwrap();
    assert_eq!(mid_invoice.status, InvoiceStatus::Open);
    let mid_intent = PaymentIntent::query()
        .filter(PaymentIntent::invoice_id.eq(mid_invoice.id))
        .first()
        .await?
        .unwrap();
    assert_ne!(mid_intent.status, IntentStatus::Failed);

    // Now simulate confirmed outputs arriving on both addresses.
    for output in &outputs {
        node.pay_at_daa(
            output["address"].as_str().unwrap(),
            &tx_id,
            output["amountSompi"].as_str().unwrap().parse().unwrap(),
            Some(1_000),
        );
    }

    app.job(ObservePayments).await.assert_succeeded();

    app.get(&url)
        .await
        .assert_ok()
        .assert_json_path("status", "paid")
        .assert_json_path("payment.state", "paid");

    Ok(())
}
