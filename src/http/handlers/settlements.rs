//! Settling an escrow as its arbiters decided. Admins and internal services share these.

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::settlements::{self, ArbiterSignature};
use crate::models::{Decision, Invoice};

#[laravel::input]
#[validate(anyone)]
pub struct ArbiterSignatures {
    #[serde(default)]
    signatures: Vec<ArbiterSignature>,
    /// The customer's signature for the network fee. Only refunds need it.
    fee_signature: Option<String>,
}

pub async fn draft_release(invoice: Invoice) -> laravel::Result<Json<Value>> {
    Ok(Json(settlements::draft_arbitration(&invoice, Decision::Release).await?))
}

pub async fn release(invoice: Invoice, Valid(input): Valid<ArbiterSignatures>) -> laravel::Result<Json<Value>> {
    arbitrate(&invoice, Decision::Release, &input).await
}

pub async fn draft_refund(invoice: Invoice) -> laravel::Result<Json<Value>> {
    Ok(Json(settlements::draft_arbitration(&invoice, Decision::Refund).await?))
}

pub async fn refund(invoice: Invoice, Valid(input): Valid<ArbiterSignatures>) -> laravel::Result<Json<Value>> {
    arbitrate(&invoice, Decision::Refund, &input).await
}

async fn arbitrate(invoice: &Invoice, decision: Decision, input: &ArbiterSignatures) -> laravel::Result<Json<Value>> {
    let tx_id = settlements::arbitrate(invoice, decision, &input.signatures, input.fee_signature.as_deref()).await?;

    Ok(Json(json!({ "tx_id": tx_id })))
}
