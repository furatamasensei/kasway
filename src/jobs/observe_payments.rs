use std::collections::{BTreeSet, HashSet};

use futures_util::future::try_join_all;
use laravel::container::Inject;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use serde_json::json;

use crate::actions::{invoices, webhooks};
use crate::config::kasway::Payments;
use crate::models::{
    CovenantState, EngagementStatus, EvaluatorEngagement, IndexerCheckpoint, IntentStatus, Invoice, InvoiceStatus,
    ObservationStatus, PaymentAnomaly, PaymentIntent, PaymentObservation, SettlementMode, Store, WebhookEventType,
};
use crate::services::kaspa_node::{KaspaNode, Unspent};

const SOURCE: &str = "chain_observer";

/// Check submitted transactions against our own node. Nothing else can mark a payment as received.
#[derive(Queueable)]
pub struct ObservePayments;

#[job]
impl ObservePayments {
    async fn handle(self, node: Inject<dyn KaspaNode>) -> laravel::Result<()> {
        let submitted = PaymentIntent::query()
            .filter(PaymentIntent::covenant_state.eq(CovenantState::AwaitingFunding))
            .filter(PaymentIntent::tx_id.is_not_null())
            .filter(
                PaymentIntent::covenant_address.is_not_null()
                    | PaymentIntent::settlement_mode.eq(SettlementMode::Direct),
            )
            .has_where(PaymentIntent::invoice, Invoice::status.eq(InvoiceStatus::Open))
            .with(PaymentIntent::invoice.with(Invoice::store.with(Store::user)))
            .order_by(PaymentIntent::updated_at)
            .limit(25)
            .get()
            .await?;
        let score = node.clock().await?.virtual_daa_score;

        for mut intent in submitted {
            if let Err(error) = observe(&*node, &mut intent, score).await {
                laravel::report(error);
            }

            // Waiting payments take turns, so old ones that never arrive can't crowd out the rest.
            update!(intent {
                updated_at: laravel::now()
            })
            .await?;
        }

        let config = laravel::config();
        let network = &config.section::<Payments>().network;

        IndexerCheckpoint::update_or_create(
            IndexerCheckpoint::network.eq(network) & IndexerCheckpoint::source.eq(SOURCE),
            create!(IndexerCheckpoint {
                network,
                source: SOURCE,
                virtual_daa_score: score
            }),
        )
        .await?;

        Ok(())
    }
}

/// Observes a single submitted payment intent once. Returns `true` when the intent is
/// no longer waiting in `AwaitingFunding` (settled, funded, failed, or invoice closed).
pub async fn observe_intent(intent_id: u64) -> laravel::Result<bool> {
    let Some(mut intent) = PaymentIntent::query()
        .filter(PaymentIntent::id.eq(intent_id))
        .with(PaymentIntent::invoice.with(Invoice::store.with(Store::user)))
        .first()
        .await?
    else {
        return Ok(true);
    };

    if intent.covenant_state != CovenantState::AwaitingFunding
        || intent.tx_id.is_none()
        || intent.invoice.status != InvoiceStatus::Open
    {
        return Ok(true);
    }

    let node = laravel::resolve::<dyn KaspaNode>().await?;
    let score = node.clock().await?.virtual_daa_score;
    observe(&*node, &mut intent, score).await?;
    update!(intent {
        updated_at: laravel::now()
    })
    .await?;

    let still_waiting = PaymentIntent::query()
        .filter(PaymentIntent::id.eq(intent_id))
        .filter(PaymentIntent::covenant_state.eq(CovenantState::AwaitingFunding))
        .exists()
        .await?;

    Ok(!still_waiting)
}

async fn observe(node: &dyn KaspaNode, intent: &mut PaymentIntent, score: i64) -> laravel::Result<()> {
    if intent.settlement_mode == SettlementMode::Direct {
        return observe_direct(node, intent, score).await;
    }

    let (Some(address), Some(tx_id)) = (intent.covenant_address.clone(), intent.tx_id.clone()) else {
        return Ok(());
    };
    let mut outputs = node.unspent(&address).await?;
    outputs.retain(|output| output.transaction_id == tx_id);

    if outputs.is_empty() {
        return Ok(());
    }

    let problem = mismatch(&outputs, intent.funding_sompi());
    let accepted_at = outputs.iter().filter_map(|output| output.block_daa_score).min();
    let confirmations = accepted_at.map_or(0, |accepted| (score - accepted).max(0));
    let required = intent
        .invoice
        .store
        .user
        .effective_confirmation_policy()
        .required_for(intent.invoice.total_amount);

    let status = match problem {
        Some(_) => ObservationStatus::Mismatched,
        None if confirmations >= required => ObservationStatus::Settled,
        None => ObservationStatus::Matched,
    };

    db::transaction(async |_| {
        record(intent, &address, &tx_id, &outputs, status, confirmations).await?;

        let now = laravel::now();

        if let Some(reason) = problem {
            update!(intent {
                status: IntentStatus::Failed,
                covenant_state: CovenantState::Failed,
                failure_reason: reason,
                observed_at: &now,
            })
            .await?;
            create!(PaymentAnomaly {
                payment_intent_id: intent.id,
                tx_id: &tx_id,
                reason
            })
            .await?;

            return Ok(());
        }

        update!(intent {
            status: IntentStatus::Verified,
            observed_at: &now
        })
        .await?;

        if status != ObservationStatus::Settled {
            return Ok(());
        }

        update!(intent {
            covenant_state: CovenantState::Funded,
            verified_at: &now
        })
        .await?;

        if let Some(engagement_id) = intent.engagement_id {
            update!(EvaluatorEngagement::query().filter(EvaluatorEngagement::id.eq(engagement_id)) {
                status: EngagementStatus::Funded,
            })
            .await?;
        }

        let extra = json!({ "tx_id": tx_id, "confirmations": confirmations });
        webhooks::emit_invoice(WebhookEventType::PaymentConfirmed, intent.invoice_id, extra).await
    })
    .await
}

/// Verifies a direct KPR-1 split transaction 1-to-1 against the signed intent outputs.
/// Marks the invoice paid immediately once confirmations meet the merchant policy.
async fn observe_direct(node: &dyn KaspaNode, intent: &mut PaymentIntent, score: i64) -> laravel::Result<()> {
    let Some(tx_id) = intent.tx_id.clone() else {
        return Ok(());
    };
    let signed = intent.signed()?;
    let expected: Vec<(String, i64)> = signed["outputs"]
        .as_array()
        .ok_or_else(|| laravel::Error::msg("Direct intent is missing signed outputs."))?
        .iter()
        .map(|entry| {
            let address = entry["address"]
                .as_str()
                .ok_or_else(|| laravel::Error::msg("Direct intent output is missing address."))?;
            let amount = entry["amountSompi"]
                .as_str()
                .and_then(|value| value.parse::<i64>().ok())
                .ok_or_else(|| laravel::Error::msg("Direct intent output has invalid amountSompi."))?;
            Ok((address.to_owned(), amount))
        })
        .collect::<laravel::Result<_>>()?;

    if expected.is_empty() {
        return Err(laravel::Error::msg("Direct intent has empty outputs."));
    }

    let unique_addresses: BTreeSet<&str> = expected.iter().map(|(addr, _)| addr.as_str()).collect();
    let batches = try_join_all(unique_addresses.into_iter().map(|address| async move {
        let outputs = node.unspent(address).await?;
        Ok::<_, laravel::Error>((address, outputs))
    }))
    .await?;

    let mut found: Vec<(String, Unspent)> = Vec::new();
    for (address, outputs) in batches {
        for output in outputs {
            if output.transaction_id == tx_id {
                found.push((address.to_owned(), output));
            }
        }
    }

    if found.is_empty() {
        return Ok(());
    }

    // Match every signed output 1-to-1 so duplicate required outputs cannot share a single UTXO.
    let mut used = HashSet::new();
    let mut all_matched = true;
    let mut matched_outputs = Vec::with_capacity(expected.len());
    for (address, amount) in &expected {
        let Some(pos) = found
            .iter()
            .enumerate()
            .position(|(idx, (addr, output))| !used.contains(&idx) && addr == address && output.amount == *amount)
        else {
            all_matched = false;
            break;
        };
        used.insert(pos);
        matched_outputs.push(found[pos].clone());
    }

    let problem = (!all_matched).then_some("direct_outputs_mismatch");
    let accepted_at = found.iter().filter_map(|(_, output)| output.block_daa_score).min();
    let confirmations = accepted_at.map_or(0, |accepted| (score - accepted).max(0));
    let required = intent
        .invoice
        .store
        .user
        .effective_confirmation_policy()
        .required_for(intent.invoice.total_amount);

    // Multi-address UTXO queries can straddle a block boundary while the node is indexing;
    // never permanently mark a direct payment failed before confirmations reach the threshold.
    if problem.is_some() && confirmations < required {
        return Ok(());
    }

    let status = match problem {
        Some(_) => ObservationStatus::Mismatched,
        None if confirmations >= required => ObservationStatus::Settled,
        None => ObservationStatus::Matched,
    };

    let recorded: Vec<(String, Unspent)> = if problem.is_none() { matched_outputs } else { found };
    let seen: Vec<_> = recorded
        .iter()
        .map(|(address, output)| json!({ "address": address, "index": output.index, "amount": output.amount }))
        .collect();
    let total_seen: i64 = recorded.iter().map(|(_, output)| output.amount).sum();

    db::transaction(async |_| {
        PaymentObservation::update_or_create(
            PaymentObservation::payment_intent_id.eq(intent.id) & PaymentObservation::tx_id.eq(&tx_id),
            create!(PaymentObservation {
                payment_intent_id: intent.id,
                tx_id: &tx_id,
                status,
                amount: total_seen,
                output_index: recorded.first().map(|(_, output)| i64::from(output.index)),
                block_daa_score: accepted_at,
                confirmations,
                outputs: json!(seen),
                settled_at: (status == ObservationStatus::Settled).then(|| laravel::now().timestamp()),
            }),
        )
        .await?;

        let now = laravel::now();
        if let Some(reason) = problem {
            update!(intent {
                status: IntentStatus::Failed,
                covenant_state: CovenantState::Failed,
                failure_reason: reason,
                observed_at: &now,
            })
            .await?;
            create!(PaymentAnomaly {
                payment_intent_id: intent.id,
                tx_id: &tx_id,
                reason
            })
            .await?;

            return Ok(());
        }

        update!(intent {
            status: IntentStatus::Verified,
            observed_at: &now,
        })
        .await?;

        if status != ObservationStatus::Settled {
            return Ok(());
        }

        let first_verified = intent.verified_at.is_none();
        if first_verified {
            update!(intent { verified_at: &now }).await?;

            let extra = json!({ "tx_id": tx_id, "confirmations": confirmations });
            webhooks::emit_invoice(WebhookEventType::PaymentConfirmed, intent.invoice_id, extra).await?;
        }

        Ok(())
    })
    .await?;

    if status == ObservationStatus::Settled {
        invoices::settle(intent.id, CovenantState::Released, InvoiceStatus::Paid, &tx_id).await?;
    }

    Ok(())
}

/// A payment must be one output of exactly the signed amount. Anything else fails closed.
fn mismatch(outputs: &[Unspent], expected: i64) -> Option<&'static str> {
    match outputs {
        [output] if output.amount == expected => None,
        [output] if output.amount < expected => Some("covenant_underfunded"),
        [_] => Some("covenant_overfunded"),
        _ => Some("covenant_output_count"),
    }
}

async fn record(
    intent: &PaymentIntent,
    address: &str,
    tx_id: &str,
    outputs: &[Unspent],
    status: ObservationStatus,
    confirmations: i64,
) -> laravel::Result<()> {
    let seen: Vec<_> = outputs
        .iter()
        .map(|output| json!({ "address": address, "index": output.index, "amount": output.amount }))
        .collect();

    PaymentObservation::update_or_create(
        PaymentObservation::payment_intent_id.eq(intent.id) & PaymentObservation::tx_id.eq(tx_id),
        create!(PaymentObservation {
            payment_intent_id: intent.id,
            tx_id,
            status,
            amount: outputs.iter().map(|output| output.amount).sum::<i64>(),
            output_index: outputs.first().map(|output| i64::from(output.index)),
            block_daa_score: outputs.iter().filter_map(|output| output.block_daa_score).min(),
            confirmations,
            outputs: json!(seen),
            settled_at: (status == ObservationStatus::Settled).then(|| laravel::now().timestamp()),
        }),
    )
    .await?;

    Ok(())
}
