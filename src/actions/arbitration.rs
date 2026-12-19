//! The evaluator marketplace and dispute protocol.
//!
//! Kasway only checks and indexes what participants sign. It holds no participant keys, and
//! messages reach it already encrypted.

use laravel::db;
use laravel::errors::Status;
use laravel::model::{FoundOrCreated, create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};

use crate::actions::intents;
use crate::models::{
    ArbitrationNonce, CaseState, CovenantState, CovenantVersion, Decision, DisputeCase, DisputeMessage,
    EngagementStatus, EvaluatorEngagement, EvaluatorFeedback, EvaluatorProfile, EvaluatorQuote, FeeKind, Invoice,
    InvoiceStatus, PartyRole, PaymentIntent, QuoteStatus,
};
use crate::services::kaspa_node::{Block, KaspaNode};
use crate::support::{Bytes32, canonical};

const PROTOCOL_VERSION: &str = "1";
const MAX_CIPHERTEXT_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error, Status)]
pub enum ArbitrationError {
    #[error("The payload's BIP-340 signature is invalid.")]
    #[status(401)]
    InvalidSignature,

    #[error("This signer already used this nonce.")]
    #[status(409)]
    NonceReplayed,
}

impl ArbitrationError {
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidSignature => "ARBITRATION_INVALID_SIGNATURE",
            Self::NonceReplayed => "ARBITRATION_NONCE_REPLAY",
        }
    }
}

/// A payload exactly as its author signed it.
#[derive(Debug, Deserialize)]
pub struct Signed {
    pub payload: Value,
    pub signature: String,
}

/// What each kind of signed payload must declare.
pub trait Payload: DeserializeOwned + Send + Sync {
    const DOMAIN: &'static str;
    const ACTIONS: &'static [&'static str];

    fn signer(&self) -> Bytes32;

    /// Limits that the field types don't already enforce.
    fn is_within_limits(&self) -> bool {
        true
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Envelope {
    domain: String,
    protocol_version: String,
    network: String,
    action: String,
    nonce: Bytes32,
    expires_at: Timestamp,
}

pub struct Verified<T> {
    terms: T,
    hash: String,
    nonce: Bytes32,
    network: String,
    expires_at: Timestamp,
    signature: String,
}

impl<T: Payload> Verified<T> {
    async fn consume_nonce(&self) -> laravel::Result<()> {
        consume_nonce(self.terms.signer(), self.nonce).await
    }
}

/// Check a payload's envelope, contents, and signature. The caller still consumes its nonce.
pub fn verify<T: Payload>(signed: &Signed) -> laravel::Result<Verified<T>> {
    let terms: T = parse(&signed.payload)?;
    let envelope = envelope::<T>(&signed.payload)?;

    if !terms.is_within_limits() {
        laravel::abort!(422, "A field of the payload is empty, too long, or out of range.");
    }

    verify_signature(&signed.payload, terms.signer(), &signed.signature)?;

    Ok(Verified {
        terms,
        hash: canonical::hash(&signed.payload),
        nonce: envelope.nonce,
        network: envelope.network,
        expires_at: envelope.expires_at,
        signature: signed.signature.to_lowercase(),
    })
}

fn envelope<T: Payload>(payload: &Value) -> laravel::Result<Envelope> {
    let envelope: Envelope = parse(payload)?;

    if envelope.domain != T::DOMAIN || envelope.protocol_version != PROTOCOL_VERSION {
        laravel::abort!(
            422,
            "The payload must use {} at protocol version {}.",
            T::DOMAIN,
            PROTOCOL_VERSION
        );
    }

    if !matches!(envelope.network.as_str(), "tn10" | "mainnet") {
        laravel::abort!(422, "The network must be tn10 or mainnet.");
    }

    if !T::ACTIONS.contains(&envelope.action.as_str()) {
        laravel::abort!(422, "The action must be one of: {}.", T::ACTIONS.join(", "));
    }

    if envelope.expires_at.is_past() {
        laravel::abort!(422, "The payload has expired.");
    }

    Ok(envelope)
}

fn verify_signature(payload: &Value, signer: Bytes32, signature: &str) -> laravel::Result<()> {
    let digest: Bytes32 = canonical::hash(payload).parse().map_err(laravel::Error::msg)?;
    let signature = hex::decode(signature).unwrap_or_default();

    if signature.len() == 64 && kasway_covenant::verify_schnorr_digest(&signer.0, &digest.0, &signature) {
        Ok(())
    } else {
        Err(ArbitrationError::InvalidSignature.into())
    }
}

async fn consume_nonce(signer: Bytes32, nonce: Bytes32) -> laravel::Result<()> {
    let (signer, nonce) = (signer.to_string(), nonce.to_string());

    let used = ArbitrationNonce::first_or_create(
        ArbitrationNonce::signer_key.eq(&signer) & ArbitrationNonce::nonce.eq(&nonce),
        create!(ArbitrationNonce {
            signer_key: &signer,
            nonce: &nonce,
            ..
        }),
    )
    .found_or_created()
    .await?;

    match used {
        FoundOrCreated::Created(_) => Ok(()),
        FoundOrCreated::Found(_) => Err(ArbitrationError::NonceReplayed.into()),
    }
}

fn parse<T: DeserializeOwned>(value: &Value) -> laravel::Result<T> {
    T::deserialize(value).map_err(|error| laravel::Error::new(422, error))
}

fn fits(text: &str, longest: usize) -> bool {
    !text.trim().is_empty() && text.len() <= longest
}

fn tags_fit(tags: &[String], most: usize) -> bool {
    tags.len() <= most && tags.iter().all(|tag| fits(tag, 64))
}

/// Wallets send amounts as strings, because JavaScript numbers can't hold every one of them.
fn integer<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    optional_integer(deserializer)?.ok_or_else(|| D::Error::custom("must be an integer"))
}

fn optional_integer<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<i64>, D::Error> {
    match Value::deserialize(deserializer)? {
        Value::Null => Ok(None),
        value => value
            .as_i64()
            .or_else(|| value.as_str()?.parse().ok())
            .map(Some)
            .ok_or_else(|| D::Error::custom("must be an integer")),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileTerms {
    profile_id: String,
    identity_key: Bytes32,
    messaging_key: Bytes32,
    pseudonym: String,
    categories: Vec<String>,
    languages: Vec<String>,
    policy_hash: Bytes32,
    fee: FeeTerms,
    #[serde(deserialize_with = "integer")]
    response_sla_seconds: i64,
    #[serde(deserialize_with = "integer")]
    decision_sla_seconds: i64,
    bond_reference: Option<String>,
    #[serde(deserialize_with = "integer")]
    profile_version: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeeTerms {
    kind: FeeKind,
    #[serde(deserialize_with = "integer")]
    value: i64,
    #[serde(deserialize_with = "integer")]
    minimum_sompi: i64,
    #[serde(default, deserialize_with = "optional_integer")]
    maximum_sompi: Option<i64>,
}

impl Payload for ProfileTerms {
    const DOMAIN: &'static str = "kasway/evaluator-profile/v1";
    const ACTIONS: &'static [&'static str] = &["publish_profile"];

    fn signer(&self) -> Bytes32 {
        self.identity_key
    }

    fn is_within_limits(&self) -> bool {
        let fee = &self.fee;
        let fee_fits = fee.value >= 0
            && fee.minimum_sompi >= 0
            && fee.maximum_sompi.is_none_or(|maximum| maximum >= fee.minimum_sompi)
            && (fee.kind == FeeKind::Fixed || fee.value <= 10_000);

        fits(&self.pseudonym, 80)
            && tags_fit(&self.categories, 16)
            && tags_fit(&self.languages, 16)
            && fee_fits
            && self.response_sla_seconds > 0
            && self.decision_sla_seconds > 0
            && self.profile_version > 0
    }
}

/// A profile's ID follows from its key, so nobody else can claim it.
pub fn profile_id(identity_key: Bytes32) -> String {
    format!("eval_{}", &canonical::sha256(identity_key.to_string())[..32])
}

/// Publish an evaluator profile, or a newer version of it. Older versions change nothing.
pub async fn publish_profile(signed: &Signed) -> laravel::Result<EvaluatorProfile> {
    let verified = verify::<ProfileTerms>(signed)?;
    let terms = &verified.terms;
    let fee = &terms.fee;
    let public_id = profile_id(terms.identity_key);

    if terms.profile_id != public_id {
        laravel::abort!(422, "The profile ID must be {}.", public_id);
    }

    db::transaction(async |_| {
        verified.consume_nonce().await?;

        let current = EvaluatorProfile::query()
            .filter(EvaluatorProfile::public_id.eq(&public_id))
            .lock_for_update()
            .first()
            .await?;

        if let Some(current) = current.filter(|current| current.version >= terms.profile_version) {
            return Ok(current);
        }

        EvaluatorProfile::update_or_create(
            EvaluatorProfile::public_id.eq(&public_id),
            create!(EvaluatorProfile {
                public_id: &public_id,
                identity_key: terms.identity_key.to_string(),
                messaging_key: terms.messaging_key.to_string(),
                pseudonym: &terms.pseudonym,
                categories: &terms.categories,
                languages: &terms.languages,
                policy_hash: terms.policy_hash.to_string(),
                fee_kind: fee.kind,
                fee_value: fee.value,
                minimum_fee_sompi: fee.minimum_sompi,
                maximum_fee_sompi: fee.maximum_sompi,
                listed_fee_sompi: if fee.kind == FeeKind::Fixed {
                    fee.value
                } else {
                    fee.minimum_sompi
                },
                response_sla_seconds: terms.response_sla_seconds,
                decision_sla_seconds: terms.decision_sla_seconds,
                bond_reference: &terms.bond_reference,
                version: terms.profile_version,
                expires_at: verified.expires_at,
                payload_hash: &verified.hash,
                signature: &verified.signature,
                ..
            }),
        )
        .await
    })
    .await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteTerms {
    quote_id: String,
    profile_id: String,
    invoice_id: String,
    customer_key: Bytes32,
    evaluator_key: Bytes32,
    case_key_commitment: Bytes32,
    policy_hash: Bytes32,
    evidence_format_hash: Bytes32,
    #[serde(deserialize_with = "integer")]
    fee_sompi: i64,
    fee_payer: String,
    #[serde(default, deserialize_with = "optional_integer")]
    fee_bps: Option<i64>,
    #[serde(default, deserialize_with = "optional_integer")]
    fee_cap_sompi: Option<i64>,
    allowed_outcomes: Vec<Decision>,
    #[serde(deserialize_with = "integer")]
    decision_sla_seconds: i64,
    dispute_deadline: String,
    reward_address: String,
    backup_evaluator_key: Option<Bytes32>,
    #[serde(deserialize_with = "integer")]
    quote_version: i64,
}

impl Payload for QuoteTerms {
    const DOMAIN: &'static str = "kasway/evaluator-quote/v1";
    const ACTIONS: &'static [&'static str] = &["issue_quote"];

    fn signer(&self) -> Bytes32 {
        self.evaluator_key
    }

    fn is_within_limits(&self) -> bool {
        fits(&self.quote_id, 255)
            && self.fee_sompi > 0
            && self.fee_payer == "customer"
            && self.fee_bps.is_none_or(|bps| (0..=10_000).contains(&bps))
            && self.fee_cap_sompi.is_none_or(|cap| cap > 0)
            && (1..=2).contains(&self.allowed_outcomes.len())
            && self.decision_sla_seconds > 0
    }
}

/// Record an evaluator's price for judging one open invoice.
pub async fn issue_quote(signed: &Signed) -> laravel::Result<EvaluatorQuote> {
    let verified = verify::<QuoteTerms>(signed)?;
    let terms = &verified.terms;

    deadline(&terms.dispute_deadline)?;

    if kasway_covenant::schnorr_pubkey_from_address(&terms.reward_address).is_err() {
        laravel::abort!(422, "The reward address must be a Schnorr P2PK Kaspa address.");
    }

    let profile = EvaluatorProfile::query()
        .filter(EvaluatorProfile::public_id.eq(&terms.profile_id))
        .first_or_fail()
        .await?;

    if profile.identity_key != terms.evaluator_key.to_string()
        || profile.policy_hash != terms.policy_hash.to_string()
        || profile.expires_at.is_past()
    {
        laravel::abort!(422, "The quote doesn't match an active evaluator profile.");
    }

    if terms.fee_sompi < profile.minimum_fee_sompi
        || profile
            .maximum_fee_sompi
            .is_some_and(|maximum| terms.fee_sompi > maximum)
    {
        laravel::abort!(422, "The fee is outside the evaluator's published bounds.");
    }

    let invoice = Invoice::query()
        .filter(Invoice::public_id.eq(&terms.invoice_id))
        .first_or_fail()
        .await?;

    if invoice.status != InvoiceStatus::Open {
        laravel::abort!(422, "The quoted invoice isn't open.");
    }

    if let Some(bps) = terms.fee_bps {
        let share = (i128::from(invoice.total_amount) * i128::from(bps) / 10_000) as i64;
        let expected = terms.fee_cap_sompi.map_or(share, |cap| cap.min(share));

        if terms.fee_sompi != expected {
            laravel::abort!(422, "The fee must be {} sompi at that rate and cap.", expected);
        }
    }

    db::transaction(async |_| {
        verified.consume_nonce().await?;

        create!(EvaluatorQuote {
            public_id: &terms.quote_id,
            profile: &profile,
            invoice: &invoice,
            customer_key: terms.customer_key.to_string(),
            case_key_commitment: terms.case_key_commitment.to_string(),
            fee_sompi: terms.fee_sompi,
            fee_bps: terms.fee_bps,
            fee_cap_sompi: terms.fee_cap_sompi,
            reward_address: &terms.reward_address,
            policy_hash: terms.policy_hash.to_string(),
            evidence_format_hash: terms.evidence_format_hash.to_string(),
            allowed_outcomes: &terms.allowed_outcomes,
            dispute_deadline: &terms.dispute_deadline,
            decision_sla_seconds: terms.decision_sla_seconds,
            backup_evaluator_key: terms.backup_evaluator_key.map(|key| key.to_string()),
            version: terms.quote_version,
            expires_at: verified.expires_at,
            payload_hash: &verified.hash,
            signature: &verified.signature,
        })
        .await
    })
    .await
}

/// Terms that the customer, the seller, and the evaluator each signed.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignedEngagement {
    pub terms: Value,
    pub customer_signature: String,
    pub seller_signature: String,
    pub evaluator_signature: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngagementTerms {
    engagement_id: String,
    #[serde(deserialize_with = "integer")]
    engagement_version: i64,
    invoice_id: String,
    order_id: Option<String>,
    case_id: String,
    quote_id: String,
    profile_id: String,
    customer_key: Bytes32,
    seller_key: Bytes32,
    evaluator_key: Bytes32,
    #[serde(rename = "messagingKeys")]
    _messaging_keys: MessagingKeys,
    case_key_commitment: Bytes32,
    policy_hash: Bytes32,
    evidence_format_hash: Bytes32,
    #[serde(deserialize_with = "integer")]
    fee_sompi: i64,
    fee_payer: String,
    #[serde(default, deserialize_with = "optional_integer")]
    fee_bps: Option<i64>,
    #[serde(default, deserialize_with = "optional_integer")]
    fee_cap_sompi: Option<i64>,
    allowed_outcomes: Vec<Decision>,
    #[serde(deserialize_with = "integer")]
    decision_sla_seconds: i64,
    dispute_deadline: String,
    reward_address: String,
}

/// Where each party receives encrypted messages. Kasway only checks that the terms name them.
#[derive(Deserialize)]
struct MessagingKeys {
    #[serde(rename = "customer")]
    _customer: Bytes32,
    #[serde(rename = "seller")]
    _seller: Bytes32,
    #[serde(rename = "evaluator")]
    _evaluator: Bytes32,
}

impl Payload for EngagementTerms {
    const DOMAIN: &'static str = "kasway/evaluator-engagement/v1";
    const ACTIONS: &'static [&'static str] = &["accept_engagement"];

    fn signer(&self) -> Bytes32 {
        self.customer_key
    }

    fn is_within_limits(&self) -> bool {
        fits(&self.engagement_id, 255)
            && fits(&self.case_id, 128)
            && self.engagement_version > 0
            && self.fee_payer == "customer"
            && self.decision_sla_seconds > 0
    }
}

impl EngagementTerms {
    /// Every term the evaluator priced must be repeated unchanged.
    fn matches(&self, quote: &EvaluatorQuote, invoice: &Invoice) -> bool {
        quote.status == QuoteStatus::Open
            && quote.invoice_id == invoice.id
            && quote.profile.public_id == self.profile_id
            && quote.profile.identity_key == self.evaluator_key.to_string()
            && quote.customer_key == self.customer_key.to_string()
            && quote.case_key_commitment == self.case_key_commitment.to_string()
            && quote.reward_address == self.reward_address
            && quote.policy_hash == self.policy_hash.to_string()
            && quote.evidence_format_hash == self.evidence_format_hash.to_string()
            && quote.dispute_deadline == self.dispute_deadline
            && quote.fee_sompi == self.fee_sompi
            && quote.fee_bps == self.fee_bps
            && quote.fee_cap_sompi == self.fee_cap_sompi
            && *quote.allowed_outcomes == self.allowed_outcomes
    }
}

/// Bind an evaluator to an invoice before the customer pays. Its escrow then uses that evaluator.
pub async fn accept_engagement(signed: &SignedEngagement) -> laravel::Result<EvaluatorEngagement> {
    let verified = verify::<EngagementTerms>(&Signed {
        payload: signed.terms.clone(),
        signature: signed.customer_signature.clone(),
    })?;
    let terms = &verified.terms;

    verify_signature(&signed.terms, terms.seller_key, &signed.seller_signature)?;
    verify_signature(&signed.terms, terms.evaluator_key, &signed.evaluator_signature)?;

    let dispute_deadline = deadline(&terms.dispute_deadline)?;

    db::transaction(async |_| {
        let invoice = Invoice::query()
            .filter(Invoice::public_id.eq(&terms.invoice_id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let mut intent = intents::find(invoice.id).await?;

        if seller_key(&intent)? != terms.seller_key {
            laravel::abort!(422, "The seller key isn't the invoice's merchant address.");
        }

        if let (Some(order_id), Some(external_id)) = (&terms.order_id, &invoice.external_id)
            && order_id != external_id
        {
            laravel::abort!(422, "The order ID isn't the invoice's external ID.");
        }

        if invoice.status != InvoiceStatus::Open || intent.covenant_state != CovenantState::Pending {
            laravel::abort!(409, "The invoice's escrow is already fixed.");
        }

        let mut quote = EvaluatorQuote::query()
            .filter(EvaluatorQuote::public_id.eq(&terms.quote_id))
            .with(EvaluatorQuote::profile)
            .lock_for_update()
            .first_or_fail()
            .await?;

        if !terms.matches(&quote, &invoice) {
            laravel::abort!(422, "The engagement doesn't match the evaluator's open quote.");
        }

        if quote.expires_at.is_past() {
            laravel::abort!(422, "The evaluator's quote has expired.");
        }

        if EvaluatorEngagement::query()
            .filter(EvaluatorEngagement::case_id.eq(&terms.case_id))
            .exists()
            .await?
        {
            laravel::abort!(409, "That case ID belongs to another engagement.");
        }

        for signer in [terms.customer_key, terms.seller_key, terms.evaluator_key] {
            consume_nonce(signer, verified.nonce).await?;
        }

        let engagement = create!(EvaluatorEngagement {
            public_id: &terms.engagement_id,
            case_id: &terms.case_id,
            invoice: &invoice,
            quote_id: quote.id,
            profile_id: quote.profile_id,
            customer_key: terms.customer_key.to_string(),
            seller_key: terms.seller_key.to_string(),
            evaluator_key: terms.evaluator_key.to_string(),
            fee_sompi: terms.fee_sompi,
            reward_address: &terms.reward_address,
            dispute_deadline,
            decision_sla_seconds: terms.decision_sla_seconds,
            terms: canonical::json(&signed.terms),
            hash: &verified.hash,
            customer_signature: signed.customer_signature.to_lowercase(),
            seller_signature: signed.seller_signature.to_lowercase(),
            evaluator_signature: signed.evaluator_signature.to_lowercase(),
        })
        .await?;

        update!(quote {
            status: QuoteStatus::Accepted
        })
        .await?;
        update!(intent {
            engagement_id: engagement.id,
            evaluator_fee_sompi: terms.fee_sompi,
            covenant_version: CovenantVersion::EscrowV3,
        })
        .await?;

        Ok(engagement)
    })
    .await
}

/// The merchant signs with the key behind their payout address.
fn seller_key(intent: &PaymentIntent) -> laravel::Result<Bytes32> {
    let signed = intent.signed()?;
    let address = signed["outputs"][0]["address"].as_str().unwrap_or_default();

    kasway_covenant::schnorr_pubkey_from_address(address)
        .map(Bytes32)
        .map_err(|error| laravel::Error::new(422, error))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaseTerms {
    engagement_id: String,
    invoice_id: String,
    case_id: String,
    opener_role: PartyRole,
    opener_key: Bytes32,
    opening_reason_hash: Bytes32,
    dispute_tx_id: Bytes32,
    dispute_covenant_address: String,
}

impl Payload for CaseTerms {
    const DOMAIN: &'static str = "kasway/dispute-open/v1";
    const ACTIONS: &'static [&'static str] = &["open_case"];

    fn signer(&self) -> Bytes32 {
        self.opener_key
    }
}

/// Open the case after its escrow moved into the dispute covenant.
pub async fn open_case(signed: &Signed) -> laravel::Result<DisputeCase> {
    let verified = verify::<CaseTerms>(signed)?;
    let terms = &verified.terms;

    db::transaction(async |_| {
        let mut engagement = EvaluatorEngagement::query()
            .filter(EvaluatorEngagement::public_id.eq(&terms.engagement_id))
            .with(EvaluatorEngagement::invoice)
            .lock_for_update()
            .first_or_fail()
            .await?;
        let mut intent = intents::find(engagement.invoice_id).await?;

        if terms.opener_role == PartyRole::Evaluator {
            laravel::abort!(422, "Only the customer or the seller can open a case.");
        }

        ensure_role(&engagement, terms.opener_role, terms.opener_key)?;

        if engagement.case_id != terms.case_id || engagement.invoice.public_id != terms.invoice_id {
            laravel::abort!(422, "The case doesn't match the signed engagement.");
        }

        if engagement.status != EngagementStatus::Funded || intent.covenant_state != CovenantState::DisputeSubmitted {
            laravel::abort!(
                422,
                "Move the escrow into its dispute covenant before opening the case."
            );
        }

        if intent.dispute_address.as_ref() != Some(&terms.dispute_covenant_address) {
            laravel::abort!(422, "The dispute address isn't the one fixed before payment.");
        }

        verified.consume_nonce().await?;

        let case = create!(DisputeCase {
            public_id: &terms.case_id,
            engagement: &engagement,
            invoice_id: engagement.invoice_id,
            opener_role: terms.opener_role,
            opener_key: terms.opener_key.to_string(),
            opening_reason_hash: terms.opening_reason_hash.to_string(),
            opening_payload_hash: &verified.hash,
            opening_signature: &verified.signature,
            dispute_tx_id: terms.dispute_tx_id.to_string(),
            dispute_address: &terms.dispute_covenant_address,
            decision_due_at: laravel::now().plus(engagement.decision_sla_seconds.seconds()),
        })
        .await?;

        update!(engagement {
            status: EngagementStatus::Disputed
        })
        .await?;
        update!(intent {
            covenant_state: CovenantState::DisputeOpen
        })
        .await?;

        Ok(case)
    })
    .await
}

/// A signed message and the transaction that commits to it. The anchor stays outside the
/// signature: it commits to the hash of the signed message, so the message can't contain it.
#[derive(Debug, Deserialize)]
pub struct AnchoredMessage {
    #[serde(flatten)]
    pub signed: Signed,
    pub anchor: Anchor,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Anchor {
    pub chain_tx_id: Bytes32,
    pub commitment: Bytes32,
    pub block_hash: Option<Bytes32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageTerms {
    case_id: String,
    message_id: String,
    #[serde(deserialize_with = "integer")]
    sequence: i64,
    previous_message_hash: Option<String>,
    participant_role: PartyRole,
    sender_key: Bytes32,
    payload_hash: Bytes32,
    ciphertext: String,
}

impl Payload for MessageTerms {
    const DOMAIN: &'static str = "kasway/case-message/v1";
    const ACTIONS: &'static [&'static str] = &["negotiation", "evidence", "question", "response", "statement"];

    fn signer(&self) -> Bytes32 {
        self.sender_key
    }

    fn is_within_limits(&self) -> bool {
        fits(&self.message_id, 255) && fits(&self.ciphertext, MAX_CIPHERTEXT_BYTES)
    }
}

/// Append an encrypted message to a case.
pub async fn append_message(case: &DisputeCase, message: &AnchoredMessage) -> laravel::Result<DisputeMessage> {
    let verified = verify::<MessageTerms>(&message.signed)?;
    let terms = &verified.terms;
    let anchor = &message.anchor;

    ensure_case(case, &terms.case_id)?;

    if anchor.commitment.to_string() != verified.hash {
        laravel::abort!(422, "The anchor must commit to the signed message's hash.");
    }

    // Without a block, the anchor is only the sender's claim.
    let daa_score = match anchor.block_hash {
        Some(hash) => Some(verify_anchor(hash, anchor).await?),
        None => None,
    };

    db::transaction(async |_| {
        let case = locked_case(case.id).await?;

        ensure_role(&case.engagement, terms.participant_role, terms.sender_key)?;

        let head = DisputeMessage::query()
            .filter(DisputeMessage::case_id.eq(case.id))
            .order_by(DisputeMessage::sequence.desc())
            .first()
            .await?;
        let previous_hash = terms.previous_message_hash.as_deref().filter(|hash| !hash.is_empty());
        let sequence = head.as_ref().map_or(0, |head| head.sequence + 1);

        if previous_hash != head.as_ref().map(|head| head.envelope_hash.as_str()) {
            laravel::abort!(409, "The previous message hash isn't the case's latest message.");
        }

        if terms.sequence != i64::from(sequence) {
            laravel::abort!(409, "The message's sequence must be {}.", sequence);
        }

        verified.consume_nonce().await?;

        create!(DisputeMessage {
            public_id: &terms.message_id,
            dispute_case: &case,
            sequence,
            previous_hash,
            sender_role: terms.participant_role,
            sender_key: terms.sender_key.to_string(),
            payload_hash: terms.payload_hash.to_string(),
            ciphertext: &terms.ciphertext,
            envelope_hash: &verified.hash,
            signature: &verified.signature,
            anchor_tx_id: anchor.chain_tx_id.to_string(),
            anchor_block_hash: anchor.block_hash.map(|hash| hash.to_string()),
            anchor_status: if daa_score.is_some() { "observed" } else { "submitted" },
            anchor_daa_score: daa_score,
        })
        .await
    })
    .await
}

async fn verify_anchor(block_hash: Bytes32, anchor: &Anchor) -> laravel::Result<i64> {
    let node = laravel::resolve::<dyn KaspaNode>().await?;

    let Some(block) = node.block(&block_hash.to_string()).await? else {
        laravel::abort!(422, "The anchor's block doesn't exist.");
    };

    if !is_anchored(&block, anchor) {
        laravel::abort!(
            422,
            "The anchor's block has no transaction that commits to this message."
        );
    }

    Ok(block.daa_score)
}

/// Finding the transaction isn't enough: its payload must hash to the message.
fn is_anchored(block: &Block, anchor: &Anchor) -> bool {
    let id = anchor.chain_tx_id.to_string();
    let commitment = anchor.commitment.to_string();

    block
        .transactions
        .iter()
        .any(|transaction| transaction.id == id && canonical::sha256(&transaction.payload) == commitment)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitTerms {
    case_id: String,
    evaluator_key: Bytes32,
    decision_commitment: Bytes32,
    chain_tx_id: Bytes32,
}

impl Payload for CommitTerms {
    const DOMAIN: &'static str = "kasway/evaluator-decision-commit/v1";
    const ACTIONS: &'static [&'static str] = &["commit_decision"];

    fn signer(&self) -> Bytes32 {
        self.evaluator_key
    }
}

/// Lock in a decision without showing it yet.
pub async fn commit_decision(case: &DisputeCase, signed: &Signed) -> laravel::Result<DisputeCase> {
    let verified = verify::<CommitTerms>(signed)?;
    let terms = &verified.terms;

    ensure_case(case, &terms.case_id)?;

    db::transaction(async |_| {
        let mut case = locked_case(case.id).await?;

        ensure_role(&case.engagement, PartyRole::Evaluator, terms.evaluator_key)?;

        if case.state != CaseState::Open {
            laravel::abort!(409, "The case isn't waiting for a decision.");
        }

        verified.consume_nonce().await?;
        update!(case {
            state: CaseState::Committed,
            decision_commitment: terms.decision_commitment.to_string(),
            decision_commit_tx_id: terms.chain_tx_id.to_string(),
            decision_signature: &verified.signature,
        })
        .await?;

        Ok(case)
    })
    .await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevealTerms {
    case_id: String,
    evaluator_key: Bytes32,
    outcome: Decision,
    reason_hash: Bytes32,
    salt: Bytes32,
    chain_tx_id: Bytes32,
}

impl Payload for RevealTerms {
    const DOMAIN: &'static str = "kasway/evaluator-decision-reveal/v1";
    const ACTIONS: &'static [&'static str] = &["reveal_decision"];

    fn signer(&self) -> Bytes32 {
        self.evaluator_key
    }
}

/// Reveal the committed decision, which must hash to the commitment.
pub async fn reveal_decision(case: &DisputeCase, signed: &Signed) -> laravel::Result<DisputeCase> {
    let verified = verify::<RevealTerms>(signed)?;
    let terms = &verified.terms;

    ensure_case(case, &terms.case_id)?;

    db::transaction(async |_| {
        let mut case = locked_case(case.id).await?;

        ensure_role(&case.engagement, PartyRole::Evaluator, terms.evaluator_key)?;

        if case.state != CaseState::Committed {
            laravel::abort!(409, "The case has no committed decision to reveal.");
        }

        // Use the evaluator's own spelling of these hashes: it is what they committed to.
        let commitment = canonical::hash(&json!({
            "domain": "kasway/evaluator-decision/v1",
            "protocolVersion": PROTOCOL_VERSION,
            "network": verified.network,
            "engagementHash": case.engagement.hash,
            "caseId": case.public_id,
            "outcome": terms.outcome,
            "reasonHash": signed.payload["reasonHash"],
            "salt": signed.payload["salt"],
        }));

        if case.decision_commitment.as_ref() != Some(&commitment) {
            laravel::abort!(422, "The decision doesn't match its commitment.");
        }

        verified.consume_nonce().await?;
        update!(case {
            state: CaseState::Revealed,
            decision_outcome: terms.outcome,
            decision_reason_hash: terms.reason_hash.to_string(),
            decision_salt: terms.salt.to_string(),
            decision_signature: &verified.signature,
            decision_reveal_tx_id: terms.chain_tx_id.to_string(),
        })
        .await?;

        Ok(case)
    })
    .await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackTerms {
    case_id: String,
    feedback_id: String,
    author_role: PartyRole,
    author_key: Bytes32,
    #[serde(deserialize_with = "integer")]
    score: i64,
    tags: Vec<String>,
}

impl Payload for FeedbackTerms {
    const DOMAIN: &'static str = "kasway/evaluator-feedback/v1";
    const ACTIONS: &'static [&'static str] = &["submit_feedback"];

    fn signer(&self) -> Bytes32 {
        self.author_key
    }

    fn is_within_limits(&self) -> bool {
        fits(&self.feedback_id, 255) && (1..=5).contains(&self.score) && tags_fit(&self.tags, 8)
    }
}

/// Rate the evaluator of a settled case, once for each party.
pub async fn submit_feedback(case: &DisputeCase, signed: &Signed) -> laravel::Result<EvaluatorFeedback> {
    let verified = verify::<FeedbackTerms>(signed)?;
    let terms = &verified.terms;

    ensure_case(case, &terms.case_id)?;

    db::transaction(async |_| {
        let case = locked_case(case.id).await?;

        if terms.author_role == PartyRole::Evaluator {
            laravel::abort!(422, "Evaluators can't rate their own cases.");
        }

        ensure_role(&case.engagement, terms.author_role, terms.author_key)?;

        if case.state != CaseState::Settled {
            laravel::abort!(422, "Only settled cases can be rated.");
        }

        let rated = EvaluatorFeedback::query()
            .filter(EvaluatorFeedback::case_id.eq(case.id))
            .filter(EvaluatorFeedback::author_role.eq(terms.author_role))
            .exists()
            .await?;

        if rated {
            laravel::abort!(409, "This party already rated the case.");
        }

        verified.consume_nonce().await?;

        let feedback = create!(EvaluatorFeedback {
            public_id: &terms.feedback_id,
            dispute_case: &case,
            profile_id: case.engagement.profile_id,
            author_role: terms.author_role,
            author_key: terms.author_key.to_string(),
            score: terms.score as i32,
            tags: &terms.tags,
            commitment: &verified.hash,
            signature: &verified.signature,
        })
        .await?;

        refresh_reputation(case.engagement.profile_id).await?;

        Ok(feedback)
    })
    .await
}

/// Recompute an evaluator's record from their settled cases and ratings.
pub async fn refresh_reputation(profile_id: u64) -> laravel::Result<()> {
    let mut profile = EvaluatorProfile::query()
        .lock_for_update()
        .find_or_fail(profile_id)
        .await?;

    let cases = DisputeCase::query()
        .filter(DisputeCase::state.eq(CaseState::Settled))
        .has_where(DisputeCase::engagement, EvaluatorEngagement::profile_id.eq(profile_id))
        .with(DisputeCase::messages)
        .get()
        .await?;
    let feedback = EvaluatorFeedback::query()
        .filter(EvaluatorFeedback::profile_id.eq(profile_id))
        .get()
        .await?;

    let seconds = |from: Timestamp, to: Timestamp| (to.as_millisecond() - from.as_millisecond()) as f64 / 1000.0;
    let resolutions = cases
        .iter()
        .filter_map(|case| Some(seconds(case.created_at, case.settled_at?)))
        .collect();
    let responses = cases
        .iter()
        .filter_map(|case| {
            let answers = case
                .messages
                .iter()
                .filter(|message| message.sender_role == PartyRole::Evaluator);

            Some(seconds(
                case.created_at,
                answers.map(|message| message.created_at).min()?,
            ))
        })
        .collect();
    let on_time: Vec<f64> = cases
        .iter()
        .map(|case| {
            if case.settled_at.is_some_and(|at| at <= case.decision_due_at) {
                1.0
            } else {
                0.0
            }
        })
        .collect();
    let scores = |role| -> Vec<f64> {
        feedback
            .iter()
            .filter(|entry| entry.author_role == role)
            .map(|entry| f64::from(entry.score))
            .collect()
    };
    let decided = |outcome| {
        cases
            .iter()
            .filter(|case| case.decision_outcome == Some(outcome))
            .count() as i64
    };

    update!(profile {
        verified_cases: cases.len() as i64,
        ratings: feedback.len() as i64,
        customer_average: average(&scores(PartyRole::Customer)),
        seller_average: average(&scores(PartyRole::Seller)),
        rating: average(&feedback.iter().map(|entry| f64::from(entry.score)).collect::<Vec<_>>()).unwrap_or(0.0),
        median_response_seconds: median(responses),
        median_resolution_seconds: median(resolutions),
        sla_completion_rate: average(&on_time),
        released_cases: decided(Decision::Release),
        refunded_cases: decided(Decision::Refund),
    })
    .await?;

    Ok(())
}

fn average(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

fn median(mut values: Vec<f64>) -> Option<f64> {
    values.sort_by(f64::total_cmp);

    let middle = values.len() / 2;
    let upper = *values.get(middle)?;

    Some(if values.len().is_multiple_of(2) {
        (values[middle - 1] + upper) / 2.0
    } else {
        upper
    })
}

async fn locked_case(id: u64) -> laravel::Result<DisputeCase> {
    DisputeCase::query()
        .with(DisputeCase::engagement)
        .lock_for_update()
        .find_or_fail(id)
        .await
}

fn ensure_case(case: &DisputeCase, case_id: &str) -> laravel::Result<()> {
    if case.public_id != case_id {
        laravel::abort!(422, "The payload is about another case.");
    }

    Ok(())
}

fn ensure_role(engagement: &EvaluatorEngagement, role: PartyRole, key: Bytes32) -> laravel::Result<()> {
    if engagement.key_of(role) != key.to_string() {
        laravel::abort!(403, "That key doesn't hold this role in the engagement.");
    }

    Ok(())
}

fn deadline(value: &str) -> laravel::Result<Timestamp> {
    parse(&json!(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::kaspa_node::BlockTransaction;

    #[test]
    fn an_anchor_needs_the_transaction_and_its_payload() {
        let anchor = |payload: &[u8]| Anchor {
            chain_tx_id: Bytes32([0xaa; 32]),
            commitment: canonical::sha256(payload).parse().unwrap(),
            block_hash: None,
        };
        let block = Block {
            daa_score: 42,
            transactions: vec![BlockTransaction {
                id: "aa".repeat(32),
                payload: b"message".to_vec(),
            }],
        };

        assert!(is_anchored(&block, &anchor(b"message")));
        assert!(!is_anchored(&block, &anchor(b"other")));
        assert!(!is_anchored(
            &Block {
                transactions: Vec::new(),
                ..block
            },
            &anchor(b"message")
        ));
    }

    #[test]
    fn medians_average_the_middle_pair() {
        assert_eq!(median(vec![3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(vec![4.0, 1.0, 2.0, 3.0]), Some(2.5));
        assert_eq!(median(Vec::new()), None);
    }
}
