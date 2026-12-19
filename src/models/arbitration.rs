use laravel::db::Json;
use laravel::model::{BelongsTo, HasMany, HasOne, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Invoice, PaymentIntent};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FeeKind {
    Fixed,
    Bps,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum QuoteStatus {
    Open,
    Accepted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EngagementStatus {
    Accepted,
    Funded,
    Disputed,
    Settled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CaseState {
    Open,
    Committed,
    Revealed,
    Settling,
    Settled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PartyRole {
    Customer,
    Seller,
    Evaluator,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Release,
    Refund,
}

/// An evaluator's signed offer to decide disputes, with the record they earned so far.
#[model(route_key = "public_id")]
pub struct EvaluatorProfile {
    #[serde(skip)]
    pub id: u64,
    pub public_id: String,
    pub identity_key: String,
    pub messaging_key: String,
    pub pseudonym: String,
    pub categories: Json<Vec<String>>,
    pub languages: Json<Vec<String>>,
    pub policy_hash: String,
    pub fee_kind: FeeKind,
    pub fee_value: i64,
    pub minimum_fee_sompi: i64,
    pub maximum_fee_sompi: Option<i64>,
    /// The least a case can cost, which the directory filters and sorts by.
    pub listed_fee_sompi: i64,
    pub response_sla_seconds: i64,
    pub decision_sla_seconds: i64,
    pub bond_reference: Option<String>,
    pub version: i64,
    pub expires_at: Timestamp,
    pub payload_hash: String,
    pub signature: String,
    #[default]
    pub verified_cases: i64,
    #[default]
    pub ratings: i64,
    pub customer_average: Option<f64>,
    pub seller_average: Option<f64>,
    /// The average of every score, or 0 before the first one.
    #[default]
    pub rating: f64,
    pub median_response_seconds: Option<f64>,
    pub median_resolution_seconds: Option<f64>,
    pub sla_completion_rate: Option<f64>,
    #[default]
    pub released_cases: i64,
    #[default]
    pub refunded_cases: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "profile_id")]
    pub engagements: HasMany<EvaluatorEngagement>,
    #[has_many(foreign_key = "profile_id")]
    pub feedback: HasMany<EvaluatorFeedback>,
}

#[model(route_key = "public_id")]
pub struct EvaluatorQuote {
    #[serde(skip)]
    pub id: u64,
    pub public_id: String,
    #[serde(skip)]
    pub profile_id: u64,
    #[serde(skip)]
    pub invoice_id: u64,
    pub customer_key: String,
    pub case_key_commitment: String,
    pub fee_sompi: i64,
    pub fee_bps: Option<i64>,
    pub fee_cap_sompi: Option<i64>,
    pub reward_address: String,
    pub policy_hash: String,
    pub evidence_format_hash: String,
    pub allowed_outcomes: Json<Vec<Decision>>,
    /// The exact string the evaluator signed; every engagement must repeat it.
    pub dispute_deadline: String,
    pub decision_sla_seconds: i64,
    pub backup_evaluator_key: Option<String>,
    pub version: i64,
    #[default]
    pub status: QuoteStatus,
    pub expires_at: Timestamp,
    pub payload_hash: String,
    pub signature: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub profile: BelongsTo<EvaluatorProfile>,
    #[belongs_to]
    pub invoice: BelongsTo<Invoice>,
}

/// Terms all three parties signed before the customer pays.
#[model(route_key = "public_id")]
pub struct EvaluatorEngagement {
    #[serde(skip)]
    pub id: u64,
    pub public_id: String,
    pub case_id: String,
    #[serde(skip)]
    pub invoice_id: u64,
    #[serde(skip)]
    pub quote_id: u64,
    #[serde(skip)]
    pub profile_id: u64,
    pub customer_key: String,
    pub seller_key: String,
    pub evaluator_key: String,
    pub fee_sompi: i64,
    pub reward_address: String,
    pub dispute_deadline: Timestamp,
    pub decision_sla_seconds: i64,
    pub terms: String,
    pub hash: String,
    pub customer_signature: String,
    pub seller_signature: String,
    pub evaluator_signature: String,
    #[default]
    pub status: EngagementStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub invoice: BelongsTo<Invoice>,
    #[belongs_to]
    pub profile: BelongsTo<EvaluatorProfile>,
    #[has_one(foreign_key = "engagement_id")]
    pub payment_intent: HasOne<Option<PaymentIntent>>,
    #[has_one(foreign_key = "engagement_id")]
    pub dispute_case: HasOne<Option<DisputeCase>>,
}

impl EvaluatorEngagement {
    pub fn key_of(&self, role: PartyRole) -> &str {
        match role {
            PartyRole::Customer => &self.customer_key,
            PartyRole::Seller => &self.seller_key,
            PartyRole::Evaluator => &self.evaluator_key,
        }
    }
}

/// Every signed message may be used once.
#[model]
pub struct ArbitrationNonce {
    #[serde(skip)]
    pub id: u64,
    pub signer_key: String,
    pub nonce: String,
    pub created_at: Timestamp,
}

#[model(route_key = "public_id")]
pub struct DisputeCase {
    #[serde(skip)]
    pub id: u64,
    pub public_id: String,
    #[serde(skip)]
    pub engagement_id: u64,
    #[serde(skip)]
    pub invoice_id: u64,
    #[default]
    pub state: CaseState,
    pub opener_role: PartyRole,
    pub opener_key: String,
    pub opening_reason_hash: String,
    pub opening_payload_hash: String,
    pub opening_signature: String,
    pub dispute_tx_id: String,
    pub dispute_address: String,
    pub decision_commitment: Option<String>,
    pub decision_commit_tx_id: Option<String>,
    pub decision_outcome: Option<Decision>,
    pub decision_reason_hash: Option<String>,
    pub decision_salt: Option<String>,
    pub decision_signature: Option<String>,
    pub decision_reveal_tx_id: Option<String>,
    pub settlement_tx_id: Option<String>,
    pub decision_due_at: Timestamp,
    pub settled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub engagement: BelongsTo<EvaluatorEngagement>,
    #[belongs_to]
    pub invoice: BelongsTo<Invoice>,
    #[has_many(foreign_key = "case_id")]
    pub messages: HasMany<DisputeMessage>,
}

/// An end-to-end encrypted message, chained to the one before it and anchored on-chain.
#[model(route_key = "public_id")]
pub struct DisputeMessage {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub case_id: u64,
    pub public_id: String,
    pub sequence: i32,
    pub previous_hash: Option<String>,
    pub sender_role: PartyRole,
    pub sender_key: String,
    pub payload_hash: String,
    pub ciphertext: String,
    pub envelope_hash: String,
    pub signature: String,
    pub anchor_tx_id: String,
    pub anchor_block_hash: Option<String>,
    #[default]
    pub anchor_status: String,
    pub anchor_daa_score: Option<i64>,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "case_id")]
    pub dispute_case: BelongsTo<DisputeCase>,
}

#[model(table = "evaluator_feedback", route_key = "public_id")]
pub struct EvaluatorFeedback {
    #[serde(skip)]
    pub id: u64,
    pub public_id: String,
    #[serde(skip)]
    pub case_id: u64,
    #[serde(skip)]
    pub profile_id: u64,
    pub author_role: PartyRole,
    pub author_key: String,
    pub score: i32,
    pub tags: Json<Vec<String>>,
    pub commitment: String,
    pub signature: String,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "case_id")]
    pub dispute_case: BelongsTo<DisputeCase>,
    #[belongs_to]
    pub profile: BelongsTo<EvaluatorProfile>,
}
