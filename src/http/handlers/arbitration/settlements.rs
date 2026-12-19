use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::settlements::{self, MutualSignatures, SplitShare};
use crate::models::DisputeCase;
use crate::rules::KaspaAddress;

#[laravel::input]
#[validate(anyone)]
pub struct ProposedDecision {
    #[validate(bail, required, KaspaAddress)]
    fee_payer_address: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct SignedDecision {
    #[validate(bail, required, KaspaAddress)]
    fee_payer_address: String,
    #[validate(required)]
    evaluator_signature: String,
    #[validate(required)]
    fee_signature: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ProposedSplit {
    #[validate(required, max_items(10))]
    split: Vec<SplitShare>,
    #[validate(bail, required, KaspaAddress)]
    fee_payer_address: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct SignedSplit {
    #[validate(required, max_items(10))]
    split: Vec<SplitShare>,
    #[validate(bail, required, KaspaAddress)]
    fee_payer_address: String,
    signatures: MutualSignatures,
}

pub async fn draft_decision(
    dispute_case: DisputeCase,
    Valid(input): Valid<ProposedDecision>,
) -> laravel::Result<Json<Value>> {
    Ok(Json(
        settlements::draft_decision(&dispute_case, &input.fee_payer_address).await?,
    ))
}

/// Settle a case the way its evaluator decided.
pub async fn decide(dispute_case: DisputeCase, Valid(input): Valid<SignedDecision>) -> laravel::Result<Json<Value>> {
    let tx_id = settlements::settle_decision(
        &dispute_case,
        &input.fee_payer_address,
        &input.evaluator_signature,
        &input.fee_signature,
    )
    .await?;

    Ok(Json(json!({ "tx_id": tx_id })))
}

pub async fn draft_split(
    dispute_case: DisputeCase,
    Valid(input): Valid<ProposedSplit>,
) -> laravel::Result<Json<Value>> {
    let draft = settlements::draft_dispute_settlement(&dispute_case, &input.split, &input.fee_payer_address).await?;

    Ok(Json(draft))
}

/// Settle a case the way the customer and the seller agreed, whatever the evaluator says.
pub async fn split(dispute_case: DisputeCase, Valid(input): Valid<SignedSplit>) -> laravel::Result<Json<Value>> {
    let tx_id =
        settlements::settle_dispute(&dispute_case, &input.split, &input.fee_payer_address, &input.signatures).await?;

    Ok(Json(json!({ "tx_id": tx_id })))
}
