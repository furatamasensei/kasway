//! Settling an escrow by agreement: drafts give out hashes to sign, and the signed requests
//! broadcast. The covenant checks every signature, so nobody else can trigger these.

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::settlements::{self, Agreement, MutualSignatures};
use crate::models::Invoice;

#[laravel::input]
#[validate(anyone)]
pub struct Release {
    #[validate(required)]
    customer_signature: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct Refund {
    #[validate(required)]
    merchant_signature: String,
    #[validate(required)]
    fee_signature: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ProposedSettlement {
    agreement: Agreement,
}

#[laravel::input]
#[validate(anyone)]
pub struct SignedSettlement {
    agreement: Agreement,
    signatures: MutualSignatures,
}

pub async fn draft_release(invoice: Invoice) -> laravel::Result<Json<Value>> {
    Ok(Json(settlements::draft_release(&invoice).await?))
}

pub async fn release(invoice: Invoice, Valid(input): Valid<Release>) -> laravel::Result<Json<Value>> {
    let tx_id = settlements::release(&invoice, &input.customer_signature).await?;

    Ok(Json(json!({ "tx_id": tx_id })))
}

pub async fn draft_refund(invoice: Invoice) -> laravel::Result<Json<Value>> {
    Ok(Json(settlements::draft_refund(&invoice).await?))
}

pub async fn refund(invoice: Invoice, Valid(input): Valid<Refund>) -> laravel::Result<Json<Value>> {
    let tx_id = settlements::refund(&invoice, &input.merchant_signature, &input.fee_signature).await?;

    Ok(Json(json!({ "tx_id": tx_id })))
}

pub async fn draft_settlement(
    invoice: Invoice,
    Valid(input): Valid<ProposedSettlement>,
) -> laravel::Result<Json<Value>> {
    Ok(Json(settlements::draft_settlement(&invoice, &input.agreement).await?))
}

pub async fn settle(invoice: Invoice, Valid(input): Valid<SignedSettlement>) -> laravel::Result<Json<Value>> {
    let tx_id = settlements::settle(&invoice, &input.agreement, &input.signatures).await?;

    Ok(Json(json!({ "tx_id": tx_id })))
}
