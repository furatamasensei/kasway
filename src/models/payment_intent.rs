use laravel::db::Json;
use laravel::model::{BelongsTo, HasMany, HasOne, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{EvaluatorEngagement, Invoice, SettlementMode};
use crate::support::Bytes32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IntentStatus {
    Created,
    Fetched,
    Submitted,
    Verified,
    Settled,
    Failed,
    Expired,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CovenantVersion {
    EscrowV2,
    EscrowV3,
}

/// Where the escrowed funds are. The `-ing` states are claims held while a spend is broadcast.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CovenantState {
    Pending,
    AwaitingFunding,
    Expired,
    Failed,
    Funded,
    Settling,
    Captured,
    Releasing,
    Released,
    Arbitrated,
    Refunding,
    Refunded,
    SettlingMutual,
    SettledMutual,
    OpeningDispute,
    DisputeSubmitted,
    DisputeOpen,
    DisputeSettling,
}

/// The signed KPR-1 payment request of an invoice and the covenant that escrows it.
#[model(route_key = "public_id")]
pub struct PaymentIntent {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub invoice_id: u64,
    #[serde(skip)]
    pub engagement_id: Option<u64>,
    pub public_id: String,
    #[default]
    pub status: IntentStatus,
    pub network: String,
    pub amount_sompi: i64,
    #[default]
    pub evaluator_fee_sompi: i64,
    pub canonical_hash: String,
    #[serde(skip)]
    pub canonical_intent: String,
    pub payment_request_uri: String,
    pub expires_at: Timestamp,
    /// When the keeper may release to the merchant, in milliseconds like the chain's own clock.
    pub capture_time: i64,
    pub refund_address: Option<String>,
    #[default]
    pub settlement_mode: SettlementMode,
    #[default]
    pub covenant_version: CovenantVersion,
    #[default]
    pub covenant_state: CovenantState,
    pub covenant_address: Option<String>,
    #[serde(skip)]
    pub covenant_build: Option<String>,
    pub script_hash: Option<String>,
    #[serde(skip)]
    pub redeem_script: Option<String>,
    #[serde(skip)]
    pub abi: Option<String>,
    pub dispute_address: Option<String>,
    pub dispute_script_hash: Option<String>,
    #[serde(skip)]
    pub dispute_redeem_script: Option<String>,
    #[serde(skip)]
    pub dispute_abi: Option<String>,
    #[serde(skip)]
    pub arbiter_panel: Json<Vec<Bytes32>>,
    #[default]
    #[serde(skip)]
    pub arbiter_threshold: i32,
    pub tx_id: Option<String>,
    pub failure_reason: Option<String>,
    pub dispute_tx_id: Option<String>,
    pub settlement_tx_id: Option<String>,
    pub fetched_at: Option<Timestamp>,
    pub submitted_at: Option<Timestamp>,
    pub observed_at: Option<Timestamp>,
    pub verified_at: Option<Timestamp>,
    pub settled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub invoice: BelongsTo<Invoice>,
    #[belongs_to]
    pub engagement: BelongsTo<Option<EvaluatorEngagement>>,
    #[has_many]
    pub observations: HasMany<PaymentObservation>,
    #[has_one(latest_of_many)]
    pub latest_observation: HasOne<Option<PaymentObservation>>,
}

impl PaymentIntent {
    /// What the customer locks in the covenant: the invoice total plus any evaluator fee.
    pub fn funding_sompi(&self) -> i64 {
        self.amount_sompi + self.evaluator_fee_sompi
    }

    pub fn signed(&self) -> laravel::Result<Value> {
        Ok(serde_json::from_str(&self.canonical_intent)?)
    }

    /// The wallet handed over its transaction before the payment window closed.
    pub fn submitted_in_time(&self) -> bool {
        self.tx_id.is_some() && self.submitted_at.is_some_and(|at| at <= self.expires_at)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ObservationStatus {
    Matched,
    Mismatched,
    Settled,
}

/// What an independent node reported about a submitted transaction.
#[model]
pub struct PaymentObservation {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub payment_intent_id: u64,
    pub tx_id: String,
    pub status: ObservationStatus,
    pub amount: i64,
    pub output_index: Option<i64>,
    pub block_daa_score: Option<i64>,
    #[default]
    pub confirmations: i64,
    pub outputs: Value,
    pub settled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub payment_intent: BelongsTo<PaymentIntent>,
}

#[model(table = "payment_anomalies")]
pub struct PaymentAnomaly {
    pub id: u64,
    pub payment_intent_id: u64,
    pub tx_id: String,
    pub reason: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub payment_intent: BelongsTo<PaymentIntent>,
}

#[model]
pub struct IndexerCheckpoint {
    #[serde(skip)]
    pub id: u64,
    pub network: String,
    pub source: String,
    pub virtual_daa_score: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
