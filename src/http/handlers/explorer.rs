//! Public facts about a payment, and a proof of its settlement that needs no trust in Kasway.

use laravel::container::Inject;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{IntentStatus, Invoice, InvoiceStatus, PaymentIntent};
use crate::services::intent_signer::{ALGORITHM, IntentSigner};
use crate::support::canonical;

#[laravel::query]
pub struct Options {
    /// Also return the signed intent.
    #[default]
    include_intent: bool,
}

pub async fn intent(payment_intent: PaymentIntent, Query(options): Query<Options>) -> laravel::Result<Json<Value>> {
    facts(payment_intent, options).await
}

pub async fn invoice(invoice: Invoice, Query(options): Query<Options>) -> laravel::Result<Json<Value>> {
    facts(intent_of(&invoice).await?, options).await
}

pub async fn payment_request(
    Params(canonical_hash): Params<String>,
    Query(options): Query<Options>,
) -> laravel::Result<Json<Value>> {
    let intent = PaymentIntent::query()
        .filter(PaymentIntent::canonical_hash.eq(canonical_hash.to_lowercase()))
        .first_or_fail()
        .await?;

    facts(intent, options).await
}

pub async fn transaction(
    Params(tx_id): Params<String>,
    Query(options): Query<Options>,
) -> laravel::Result<Json<Value>> {
    let mut intents = PaymentIntent::query()
        .filter(PaymentIntent::tx_id.eq(tx_id.to_lowercase()))
        .limit(2)
        .get()
        .await?;

    if intents.len() > 1 {
        laravel::abort!(409, "More than one payment claims this transaction.");
    }

    facts(intents.pop().or_abort(404)?, options).await
}

pub async fn intent_proof(payment_intent: PaymentIntent, signer: Inject<IntentSigner>) -> laravel::Result<Json<Value>> {
    proof(payment_intent, &signer).await
}

pub async fn invoice_proof(invoice: Invoice, signer: Inject<IntentSigner>) -> laravel::Result<Json<Value>> {
    proof(intent_of(&invoice).await?, &signer).await
}

async fn intent_of(invoice: &Invoice) -> laravel::Result<PaymentIntent> {
    PaymentIntent::query()
        .filter(PaymentIntent::invoice_id.eq(invoice.id))
        .first_or_fail()
        .await
}

async fn facts(mut intent: PaymentIntent, options: Options) -> laravel::Result<Json<Value>> {
    intent
        .load((PaymentIntent::invoice, PaymentIntent::latest_observation))
        .await?;

    let signed = intent.signed()?;
    let observation = intent.latest_observation.as_ref();

    Ok(Json(json!({
        "state": state(&intent),
        "payment": intent.without_relations(),
        "invoice": { "public_id": intent.invoice.public_id, "status": intent.invoice.status },
        "signature": {
            "alg": signed["signature"]["alg"],
            "key_id": signed["signature"]["keyId"],
            "intent_hash": intent.canonical_hash,
            "payload_hash_rule": "canonical_kpr1_intent_sha256",
            "signature_payload_rule": "sign_canonical_unsigned_intent",
            "canonicalization": "json_sorted_keys_utf8",
        },
        "template": signed["template"],
        "outputs": signed["outputs"],
        "observation": observation,
        "settlement": settlement(&intent),
        "canonical_intent": options.include_intent.then_some(&signed),
    })))
}

/// The one-word answer to "what happened to this payment?".
fn state(intent: &PaymentIntent) -> &'static str {
    let closed = matches!(intent.invoice.status, InvoiceStatus::Paid | InvoiceStatus::Refunded);

    match intent.status {
        _ if closed => "settled",
        IntentStatus::Settled => "settled",
        IntentStatus::Expired => "expired",
        IntentStatus::Failed => "failed_verification",
        IntentStatus::Verified => "verified_pending_settlement",
        _ if intent.latest_observation.is_some() => "observed_unverified",
        IntentStatus::Submitted => "submitted_unobserved",
        IntentStatus::Created | IntentStatus::Fetched if intent.expires_at.is_past() => "expired",
        IntentStatus::Created | IntentStatus::Fetched => "not_observed",
    }
}

fn settlement(intent: &PaymentIntent) -> Value {
    let outcome = match intent.invoice.status {
        InvoiceStatus::Paid => "settled",
        InvoiceStatus::Refunded => "refunded",
        _ => "pending",
    };

    json!({
        "outcome": outcome,
        "covenant_state": intent.covenant_state,
        "covenant_address": intent.covenant_address,
        "script_hash": intent.script_hash,
        "settlement_tx_id": intent.settlement_tx_id,
        "settled_at": intent.settled_at,
    })
}

/// Check the stored intent again instead of repeating a stored verdict. The settlement
/// transaction can be confirmed on any Kaspa node.
async fn proof(mut intent: PaymentIntent, signer: &IntentSigner) -> laravel::Result<Json<Value>> {
    intent.load(PaymentIntent::invoice).await?;

    let signed = intent.signed()?;
    let recomputed_hash = canonical::hash(&signed);
    let hash_matches = recomputed_hash == intent.canonical_hash;
    let signature_verified = signer.verifies(&signed);

    Ok(Json(json!({
        "payment": {
            "public_id": intent.public_id,
            "invoice": intent.invoice.public_id,
            "network": intent.network,
            "amount_sompi": intent.amount_sompi,
        },
        "proof": {
            "canonical_hash": intent.canonical_hash,
            "recomputed_canonical_hash": recomputed_hash,
            "canonical_hash_matches": hash_matches,
            "signature": {
                "alg": ALGORITHM,
                "public_key": signer.public_key(),
                "verified": signature_verified,
            },
            "config_commitment": signed["configCommitment"],
            "self_verified": hash_matches && signature_verified,
            "canonical_intent": signed,
        },
        "settlement": settlement(&intent),
    })))
}
