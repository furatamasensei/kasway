use laravel::http::Created;
use laravel::prelude::*;
use serde_json::{Value, json};

use super::invoices::details;
use crate::actions::invoices::{self, NewInvoice, NewItem};
use crate::models::{LinkStatus, PaymentLink, SettlementMode, Store};

pub async fn show(payment_link: PaymentLink) -> laravel::Result<Json<Value>> {
    let link = open(payment_link).await?;
    let merchant = &link.store.user;

    Ok(Json(json!({
        "public_id": link.public_id,
        "title": link.title,
        "amount": link.amount,
        "fee_delegation": link.fee_delegation,
        "merchant": { "name": merchant.name, "avatar_url": merchant.avatar_url },
        "store": { "name": link.store.name },
    })))
}

/// Create a fresh invoice for someone who opened the link.
pub async fn store(payment_link: PaymentLink) -> laravel::Result<Created<Value>> {
    let link = open(payment_link).await?;

    let mut metadata = link
        .metadata
        .clone()
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}));
    metadata["title"] = json!(link.title);
    metadata["source"] = json!("payment_link");
    metadata["payment_link"] = json!(link.public_id);

    let invoice = invoices::create(
        &link.store,
        NewInvoice {
            external_id: None,
            items: vec![NewItem {
                name: link.title.clone(),
                quantity: 1,
                unit_amount: link.amount,
                image_url: None,
            }],
            fee_delegation: link.fee_delegation,
            settlement_mode: SettlementMode::Escrow,
            country_code: link.country_code.clone(),
            metadata: Some(metadata),
            expires_at: None,
            payment_link_id: Some(link.id),
            subscription_cycle: None,
        },
    )
    .await?;

    Ok(Created(details(invoice.id).await?))
}

async fn open(mut link: PaymentLink) -> laravel::Result<PaymentLink> {
    if link.status != LinkStatus::Active {
        laravel::abort!(410, "This payment link is no longer active.");
    }

    link.load(PaymentLink::store.with(Store::user)).await?;

    Ok(link)
}
