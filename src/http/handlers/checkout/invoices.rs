use std::time::Duration;

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::{intents, invoices};
use crate::config::kasway::Covenant;
use crate::jobs::observe_intent;
use crate::models::{CovenantState, IntentStatus, Invoice, PaymentIntent, Store};
use crate::rules::KaspaAddress;

#[laravel::input]
#[validate(anyone)]
pub struct Finalization {
    /// Where the escrow returns the money if the order is refunded.
    #[validate(bail, required, KaspaAddress)]
    refund_address: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct Payment {
    #[validate(required, regex(r"\A[0-9a-fA-F]{64}\z"))]
    tx_id: String,
}

pub async fn show(invoice: Invoice) -> laravel::Result<Json<Value>> {
    Ok(Json(details(invoice.id).await?))
}

/// The signed terms a wallet checks before it pays.
pub async fn intent(invoice: Invoice) -> laravel::Result<Json<Value>> {
    Ok(Json(intents::fetch(&invoice).await?))
}

pub async fn finalize(invoice: Invoice, Valid(input): Valid<Finalization>) -> laravel::Result<Json<Value>> {
    Ok(Json(intents::finalize(&invoice, &input.refund_address).await?))
}

pub async fn pay(invoice: Invoice, Valid(input): Valid<Payment>) -> laravel::Result<Json<PaymentIntent>> {
    let arrived_at = laravel::now().timestamp();
    let intent = intents::submit(&invoice, &input.tx_id, arrived_at).await?;

    if intent.status == IntentStatus::Submitted
        && intent.covenant_state == CovenantState::AwaitingFunding
        && laravel::config().section::<Covenant>().node_url.is_some()
    {
        let intent_id = intent.id;
        // Poll directly with zero worker idle sleep; exits as soon as settled or failed.
        laravel::task::spawn(async move {
            for attempt in 0..5 {
                if attempt > 0 {
                    tokio::time::sleep(Duration::from_millis(1200)).await;
                }
                match observe_intent(intent_id).await {
                    Ok(true) => break,
                    Ok(false) => {}
                    Err(error) => laravel::report(error),
                }
            }
        });
    }

    Ok(Json(intent))
}

/// An invoice as its customer sees it.
///
/// It leaves out the escrow address on purpose: wallets must take it from the signed receipt.
pub async fn details(invoice_id: u64) -> laravel::Result<Value> {
    invoices::expire_if_due(invoice_id).await?;

    let invoice = Invoice::query()
        .with((Invoice::items, Invoice::store.with(Store::user)))
        .with(Invoice::payment_intent.with(PaymentIntent::latest_observation))
        .find_or_fail(invoice_id)
        .await?;
    let payment = invoices::summarize(&invoice, &invoice.store.user.effective_confirmation_policy());
    let store = json!({ "name": invoice.store.name });

    let mut body = serde_json::to_value(invoice.without_relations())?;
    body["items"] = json!(&*invoice.items);
    body["payment_intent"] = json!(invoice.payment_intent.as_ref());
    body["store"] = store;
    body["payment"] = json!(payment);

    if let Some(fields) = body.as_object_mut() {
        fields.shift_remove("payment_address");
    }

    Ok(body)
}
