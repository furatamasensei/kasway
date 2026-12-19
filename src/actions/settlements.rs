use kasway_covenant::KeeperKey;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::{arbitration, intents, invoices};
use crate::config::kasway::Covenant as CovenantConfig;
use crate::models::{
    CaseState, CovenantState, Decision, DisputeCase, EvaluatorEngagement, Invoice, InvoiceStatus, PartyRole,
    PaymentIntent,
};
use crate::services::covenant::{Authority, Covenant, Draft, Spend};
use crate::services::kaspa_node::KaspaNode;

const SIGNATURE_BYTES: usize = 65;

/// A finalized escrow that is ready for one kind of spend.
struct Escrow {
    intent: PaymentIntent,
    covenant: Covenant,
}

/// One arbiter's signature and their place in the panel.
#[laravel::input]
#[derive(Clone, Debug)]
pub struct ArbiterSignature {
    #[validate(required)]
    pub index: u32,
    #[validate(required)]
    pub signature: String,
}

#[laravel::input]
#[derive(Clone, Debug)]
pub struct SplitShare {
    #[validate(required)]
    pub address: String,
    #[validate(required, min_value(1))]
    pub amount: u64,
}

impl Escrow {
    async fn of(invoice: &Invoice, state: CovenantState) -> laravel::Result<Self> {
        let intent = intents::find(invoice.id).await?;

        if intent.covenant_state != state {
            laravel::abort!(409, "The escrow isn't in a state that allows this.");
        }

        let covenant = Covenant::stored(&intent, intent.engagement.as_ref())?;

        Ok(Self { intent, covenant })
    }

    async fn draft(&self, spend: &Spend) -> laravel::Result<Draft> {
        let node = laravel::resolve::<dyn KaspaNode>().await?;

        self.covenant.draft(&*node, spend).await
    }

    /// Broadcast a spend while holding the escrow, so two parties can't spend it at once.
    async fn spend(&self, hold: CovenantState, spend: &Spend, authority: &Authority) -> laravel::Result<String> {
        let draft = self.draft(spend).await?;

        self.broadcast(hold, draft, authority).await
    }

    async fn broadcast(&self, hold: CovenantState, draft: Draft, authority: &Authority) -> laravel::Result<String> {
        let node = laravel::resolve::<dyn KaspaNode>().await?;
        let transaction = self.covenant.authorize(draft, authority)?;
        let ready = self.intent.covenant_state;

        if !swap_state(self.intent.id, ready, hold).await? {
            laravel::abort!(409, "The escrow is already being settled.");
        }

        match node.submit(transaction).await {
            Ok(tx_id) => Ok(tx_id),
            Err(error) => {
                swap_state(self.intent.id, hold, ready).await?;

                Err(error.into())
            }
        }
    }
}

async fn swap_state(intent_id: u64, from: CovenantState, to: CovenantState) -> laravel::Result<bool> {
    let changed = update!(PaymentIntent::query()
        .filter(PaymentIntent::id.eq(intent_id))
        .filter(PaymentIntent::covenant_state.eq(from)) { covenant_state: to })
    .await?;

    Ok(changed > 0)
}

/// Pay the merchant once the capture window passed without a dispute.
pub async fn capture(invoice: &Invoice) -> laravel::Result<()> {
    let escrow = Escrow::of(invoice, CovenantState::Funded).await?;
    let tx_id = escrow
        .spend(
            CovenantState::Settling,
            &Spend::Release { captured: true },
            &Authority::Captured,
        )
        .await?;

    invoices::settle(escrow.intent.id, CovenantState::Captured, InvoiceStatus::Paid, &tx_id).await
}

pub async fn draft_release(invoice: &Invoice) -> laravel::Result<Value> {
    let escrow = Escrow::of(invoice, CovenantState::Funded).await?;

    Ok(escrow.draft(&Spend::Release { captured: false }).await?.to_json())
}

/// Pay the merchant early because the customer confirmed the purchase.
pub async fn release(invoice: &Invoice, customer_signature: &str) -> laravel::Result<String> {
    let escrow = Escrow::of(invoice, CovenantState::Funded).await?;
    let authority = Authority::Customer(signature(customer_signature)?);
    let tx_id = escrow
        .spend(
            CovenantState::Releasing,
            &Spend::Release { captured: false },
            &authority,
        )
        .await?;

    invoices::settle(escrow.intent.id, CovenantState::Released, InvoiceStatus::Paid, &tx_id).await?;

    Ok(tx_id)
}

pub async fn draft_refund(invoice: &Invoice) -> laravel::Result<Value> {
    let escrow = Escrow::of(invoice, CovenantState::Funded).await?;
    let fee_payer = escrow.covenant.merchant_address();
    let mut draft = escrow
        .draft(&Spend::Refund {
            fee_payer: fee_payer.clone(),
        })
        .await?
        .to_json();
    draft["fee_payer_address"] = json!(fee_payer);

    Ok(draft)
}

/// Return the payment because the merchant agreed. The merchant pays the network fee.
pub async fn refund(invoice: &Invoice, merchant_signature: &str, fee_signature: &str) -> laravel::Result<String> {
    let escrow = Escrow::of(invoice, CovenantState::Funded).await?;
    let spend = Spend::Refund {
        fee_payer: escrow.covenant.merchant_address(),
    };
    let authority = Authority::Merchant {
        signature: signature(merchant_signature)?,
        fee: signature(fee_signature)?,
    };
    let tx_id = escrow.spend(CovenantState::Refunding, &spend, &authority).await?;

    invoices::settle(
        escrow.intent.id,
        CovenantState::Refunded,
        InvoiceStatus::Refunded,
        &tx_id,
    )
    .await?;

    Ok(tx_id)
}

/// How the customer and the merchant agreed to divide the escrow.
#[laravel::input]
#[derive(Clone, Debug)]
pub struct Agreement {
    #[validate(required, max_items(10))]
    pub split: Vec<SplitShare>,
    /// Who pays the network fee: the customer or the seller.
    #[validate(required)]
    pub fee_payer: PartyRole,
}

impl Agreement {
    fn spend(&self, covenant: &Covenant) -> Spend {
        Spend::Settle {
            split: shares(&self.split),
            fee_payer: match self.fee_payer {
                PartyRole::Seller => covenant.merchant_address(),
                _ => covenant.customer_address(),
            },
        }
    }
}

/// The three signatures a mutual settlement needs.
#[laravel::input]
#[derive(Clone, Debug)]
pub struct MutualSignatures {
    #[validate(required)]
    pub customer_signature: String,
    #[validate(required)]
    pub merchant_signature: String,
    #[validate(required)]
    pub fee_signature: String,
}

impl MutualSignatures {
    fn authority(&self) -> laravel::Result<Authority> {
        Ok(Authority::Both {
            customer: signature(&self.customer_signature)?,
            merchant: signature(&self.merchant_signature)?,
            fee: signature(&self.fee_signature)?,
        })
    }
}

pub async fn draft_settlement(invoice: &Invoice, agreement: &Agreement) -> laravel::Result<Value> {
    let escrow = Escrow::of(invoice, CovenantState::Funded).await?;

    Ok(escrow.draft(&agreement.spend(&escrow.covenant)).await?.to_json())
}

pub async fn settle(
    invoice: &Invoice,
    agreement: &Agreement,
    signatures: &MutualSignatures,
) -> laravel::Result<String> {
    let escrow = Escrow::of(invoice, CovenantState::Funded).await?;
    let spend = agreement.spend(&escrow.covenant);
    let tx_id = escrow
        .spend(CovenantState::SettlingMutual, &spend, &signatures.authority()?)
        .await?;

    invoices::settle(
        escrow.intent.id,
        CovenantState::SettledMutual,
        InvoiceStatus::Paid,
        &tx_id,
    )
    .await?;

    Ok(tx_id)
}

pub async fn draft_arbitration(invoice: &Invoice, decision: Decision) -> laravel::Result<Value> {
    let escrow = Escrow::of(invoice, CovenantState::Funded).await?;
    let (panel_size, threshold) = escrow.covenant.arbiters()?;
    let spend = arbitrated(&escrow.covenant, decision);
    let mut draft = escrow.draft(&spend).await?.to_json();

    draft["arbiter_panel_size"] = json!(panel_size);
    draft["arbiter_threshold"] = json!(threshold);

    if let Spend::Refund { fee_payer } = spend {
        draft["fee_payer_address"] = json!(fee_payer);
    }

    Ok(draft)
}

/// Settle an escrow as enough of its arbiter panel decided.
pub async fn arbitrate(
    invoice: &Invoice,
    decision: Decision,
    signatures: &[ArbiterSignature],
    fee_signature: Option<&str>,
) -> laravel::Result<String> {
    let escrow = Escrow::of(invoice, CovenantState::Funded).await?;
    let (panel_size, threshold) = escrow.covenant.arbiters()?;
    let draft = escrow.draft(&arbitrated(&escrow.covenant, decision)).await?;

    let (signatures, indexes) = match development_arbiter().filter(|_| signatures.is_empty()) {
        Some(key) => (vec![draft.sign(&key)?], vec![0]),
        None => panel_signatures(signatures, panel_size, threshold)?,
    };

    let (hold, state, status, fee) = match (decision, fee_signature) {
        (Decision::Release, _) => (
            CovenantState::Releasing,
            CovenantState::Arbitrated,
            InvoiceStatus::Paid,
            None,
        ),
        (Decision::Refund, Some(fee)) => (
            CovenantState::Refunding,
            CovenantState::Refunded,
            InvoiceStatus::Refunded,
            Some(signature(fee)?),
        ),
        (Decision::Refund, None) => {
            laravel::abort!(422, "A refund needs the customer's signature for the network fee.")
        }
    };
    let tx_id = escrow
        .broadcast(
            hold,
            draft,
            &Authority::Arbiters {
                signatures,
                indexes,
                fee,
            },
        )
        .await?;

    invoices::settle(escrow.intent.id, state, status, &tx_id).await?;

    Ok(tx_id)
}

/// The customer pays the network fee of a refund, so Kasway never pays to move funds back.
fn arbitrated(covenant: &Covenant, decision: Decision) -> Spend {
    match decision {
        Decision::Release => Spend::Release { captured: false },
        Decision::Refund => Spend::Refund {
            fee_payer: covenant.customer_address(),
        },
    }
}

/// The key that may decide alone while developing. Production refuses to boot without a panel.
fn development_arbiter() -> Option<KeeperKey> {
    let config = laravel::config();
    let covenant = config.section::<CovenantConfig>();

    if config.app.env.is_production() || !covenant.arbiter_panel.0.is_empty() {
        return None;
    }

    KeeperKey::from_secret_bytes(&covenant.arbiter_secret?.0).ok()
}

fn panel_signatures(
    provided: &[ArbiterSignature],
    panel_size: usize,
    threshold: u32,
) -> laravel::Result<(Vec<Vec<u8>>, Vec<u32>)> {
    let mut provided = provided.to_vec();
    provided.sort_by_key(|signature| signature.index);

    if provided.windows(2).any(|pair| pair[0].index == pair[1].index) {
        laravel::abort!(422, "Each arbiter can sign only once.");
    }

    if provided.iter().any(|signature| signature.index as usize >= panel_size) {
        laravel::abort!(422, "The panel has only {panel_size} arbiters.");
    }

    if provided.len() < threshold as usize {
        laravel::abort!(422, "At least {threshold} of {panel_size} arbiters must sign.");
    }

    let signatures = provided
        .iter()
        .map(|entry| signature(&entry.signature))
        .collect::<laravel::Result<_>>()?;

    Ok((signatures, provided.iter().map(|entry| entry.index).collect()))
}

/// The party opening a dispute pays its network fee.
fn dispute(covenant: &Covenant, role: PartyRole) -> laravel::Result<(Spend, u32)> {
    let (fee_payer, role) = match role {
        PartyRole::Customer => (covenant.customer_address(), 0),
        PartyRole::Seller => (covenant.merchant_address(), 1),
        PartyRole::Evaluator => laravel::abort!(422, "Only the customer or the seller can open a dispute."),
    };

    Ok((Spend::OpenDispute { fee_payer }, role))
}

pub async fn draft_dispute(invoice: &Invoice, role: PartyRole) -> laravel::Result<Value> {
    let escrow = Escrow::of(invoice, CovenantState::Funded).await?;
    let (spend, _) = dispute(&escrow.covenant, role)?;
    let mut draft = escrow.draft(&spend).await?.to_json();
    draft["dispute_address"] = json!(escrow.intent.dispute_address);

    Ok(draft)
}

/// Move the escrow into its dispute covenant, where the evaluator can decide.
pub async fn open_dispute(
    invoice: &Invoice,
    role: PartyRole,
    participant_signature: &str,
    fee_signature: &str,
) -> laravel::Result<PaymentIntent> {
    let escrow = Escrow::of(invoice, CovenantState::Funded).await?;
    let (spend, role) = dispute(&escrow.covenant, role)?;
    let authority = Authority::Participant {
        signature: signature(participant_signature)?,
        role,
        fee: signature(fee_signature)?,
    };
    let tx_id = escrow.spend(CovenantState::OpeningDispute, &spend, &authority).await?;
    let mut intent = escrow.intent;

    update!(intent {
        covenant_state: CovenantState::DisputeSubmitted,
        dispute_tx_id: tx_id
    })
    .await?;

    Ok(intent)
}

async fn disputed(case: &DisputeCase, states: &[CaseState]) -> laravel::Result<(Invoice, Escrow)> {
    if !states.contains(&case.state) {
        laravel::abort!(409, "The case isn't in a state that allows this.");
    }

    let invoice = Invoice::find_or_fail(case.invoice_id).await?;
    let escrow = Escrow::of(&invoice, CovenantState::DisputeOpen).await?;

    Ok((invoice, escrow))
}

fn decided(case: &DisputeCase, fee_payer: &str) -> laravel::Result<(Decision, Spend)> {
    let outcome = case.decision_outcome.or_abort(409)?;
    let spend = Spend::Decide {
        release: outcome == Decision::Release,
        fee_payer: fee_payer.to_owned(),
    };

    Ok((outcome, spend))
}

pub async fn draft_decision(case: &DisputeCase, fee_payer: &str) -> laravel::Result<Value> {
    let (_, escrow) = disputed(case, &[CaseState::Revealed]).await?;
    let (outcome, spend) = decided(case, fee_payer)?;
    let mut draft = escrow.draft(&spend).await?.to_json();

    draft["outcome"] = json!(outcome);
    draft["evaluator_fee_sompi"] = json!(escrow.intent.evaluator_fee_sompi);

    Ok(draft)
}

/// Settle a dispute as its evaluator revealed.
pub async fn settle_decision(
    case: &DisputeCase,
    fee_payer: &str,
    evaluator_signature: &str,
    fee_signature: &str,
) -> laravel::Result<String> {
    let (_, escrow) = disputed(case, &[CaseState::Revealed]).await?;
    let (outcome, spend) = decided(case, fee_payer)?;
    let authority = Authority::Evaluator {
        signature: signature(evaluator_signature)?,
        fee: signature(fee_signature)?,
    };
    let (state, status) = match outcome {
        Decision::Release => (CovenantState::Released, InvoiceStatus::Paid),
        Decision::Refund => (CovenantState::Refunded, InvoiceStatus::Refunded),
    };
    let tx_id = escrow.spend(CovenantState::DisputeSettling, &spend, &authority).await?;

    invoices::settle(escrow.intent.id, state, status, &tx_id).await?;
    close_case(case, &tx_id).await?;

    Ok(tx_id)
}

const UNSETTLED: [CaseState; 3] = [CaseState::Open, CaseState::Committed, CaseState::Revealed];

pub async fn draft_dispute_settlement(
    case: &DisputeCase,
    split: &[SplitShare],
    fee_payer: &str,
) -> laravel::Result<Value> {
    let (_, escrow) = disputed(case, &UNSETTLED).await?;
    let spend = Spend::SettleDispute {
        split: shares(split),
        fee_payer: fee_payer.to_owned(),
    };
    let mut draft = escrow.draft(&spend).await?.to_json();

    draft["total_sompi"] = json!(escrow.covenant.total());

    Ok(draft)
}

/// Settle a dispute as both parties agreed, without waiting for the evaluator.
pub async fn settle_dispute(
    case: &DisputeCase,
    split: &[SplitShare],
    fee_payer: &str,
    signatures: &MutualSignatures,
) -> laravel::Result<String> {
    let (_, escrow) = disputed(case, &UNSETTLED).await?;
    let spend = Spend::SettleDispute {
        split: shares(split),
        fee_payer: fee_payer.to_owned(),
    };
    let tx_id = escrow
        .spend(CovenantState::DisputeSettling, &spend, &signatures.authority()?)
        .await?;

    invoices::settle(
        escrow.intent.id,
        CovenantState::SettledMutual,
        InvoiceStatus::Paid,
        &tx_id,
    )
    .await?;
    close_case(case, &tx_id).await?;

    Ok(tx_id)
}

async fn close_case(case: &DisputeCase, tx_id: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        update!(DisputeCase::query().filter(DisputeCase::id.eq(case.id)) {
            state: CaseState::Settled,
            settlement_tx_id: tx_id,
            settled_at: laravel::now(),
        })
        .await?;

        let engagement = EvaluatorEngagement::find_or_fail(case.engagement_id).await?;

        arbitration::refresh_reputation(engagement.profile_id).await
    })
    .await
}

fn shares(split: &[SplitShare]) -> Vec<(String, u64)> {
    split
        .iter()
        .map(|share| (share.address.clone(), share.amount))
        .collect()
}

/// A Schnorr signature followed by its sighash type.
fn signature(value: &str) -> laravel::Result<Vec<u8>> {
    let bytes = hex::decode(value).unwrap_or_default();

    if bytes.len() != SIGNATURE_BYTES {
        laravel::abort!(
            422,
            "A signature must be 65 bytes of hex: the Schnorr signature and its sighash type."
        );
    }

    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signed(index: u32) -> ArbiterSignature {
        ArbiterSignature {
            index,
            signature: "ab".repeat(SIGNATURE_BYTES),
        }
    }

    #[test]
    fn a_panel_needs_enough_distinct_members() {
        let (_, indexes) = panel_signatures(&[signed(2), signed(0)], 3, 2).unwrap();

        assert_eq!(indexes, [0, 2]);
        assert!(panel_signatures(&[signed(1), signed(1)], 3, 2).is_err());
        assert!(panel_signatures(&[signed(0), signed(3)], 3, 2).is_err());
        assert!(panel_signatures(&[signed(0)], 3, 2).is_err());
    }
}
