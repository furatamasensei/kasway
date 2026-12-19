use kasway_covenant::escrow_v2::{self, EscrowV2Params};
use kasway_covenant::escrow_v3::{self, DisputeV1Params, EscrowV3Contracts, EscrowV3Params};
use kasway_covenant::{Contract, CovenantError, Destination, KeeperKey, Payout, Prefix, Utxo};
use serde_json::{Value, json};

use crate::config::kasway;
use crate::models::{CovenantVersion, EvaluatorEngagement, PaymentIntent};
use crate::services::kaspa_node::{KaspaNode, Unspent};
use crate::support::Bytes32;

/// The change a fee input must leave. KIP-9 charges about 1e12 / value for each output,
/// so small change alone can push a transaction past the consensus mass cap.
const CHANGE_FLOOR: i64 = 100_000_000;

/// The escrow of one payment: its contracts and the terms they were compiled from.
pub struct Covenant {
    terms: Terms,
    prefix: Prefix,
}

enum Terms {
    V2 {
        params: EscrowV2Params,
        escrow: Contract,
    },
    V3 {
        params: EscrowV3Params,
        contracts: EscrowV3Contracts,
    },
}

/// One way to spend the escrow.
#[derive(Clone)]
pub enum Spend {
    /// To the merchant, after the capture window when `captured`.
    Release { captured: bool },
    /// Back to the customer.
    Refund { fee_payer: String },
    /// Divided as both parties agreed.
    Settle {
        split: Vec<(String, u64)>,
        fee_payer: String,
    },
    /// Into the dispute covenant.
    OpenDispute { fee_payer: String },
    /// Out of the dispute covenant, as the evaluator decided.
    Decide { release: bool, fee_payer: String },
    /// Out of the dispute covenant, divided as both parties agreed.
    SettleDispute {
        split: Vec<(String, u64)>,
        fee_payer: String,
    },
}

/// An unsigned transaction and the hashes its signers must sign.
pub struct Draft {
    transaction: Transaction,
    release: bool,
}

enum Transaction {
    V2Release(escrow_v2::ArbiterReleaseDraft),
    V2Refund(escrow_v2::ArbiterRefundDraft),
    V2Settlement(escrow_v2::SettlementDraft),
    V3(escrow_v3::SpendDraft),
}

/// The signatures that authorize a draft.
pub enum Authority {
    /// None: the capture window passed.
    Captured,
    Customer(Vec<u8>),
    Merchant {
        signature: Vec<u8>,
        fee: Vec<u8>,
    },
    Arbiters {
        signatures: Vec<Vec<u8>>,
        indexes: Vec<u32>,
        fee: Option<Vec<u8>>,
    },
    Both {
        customer: Vec<u8>,
        merchant: Vec<u8>,
        fee: Vec<u8>,
    },
    /// Role 0 is the customer and 1 the seller.
    Participant {
        signature: Vec<u8>,
        role: u32,
        fee: Vec<u8>,
    },
    Evaluator {
        signature: Vec<u8>,
        fee: Vec<u8>,
    },
}

/// What finalizing an intent stores, so later settlements never depend on a new compiler.
pub struct Artifacts {
    pub address: String,
    pub script_hash: String,
    pub redeem_script: String,
    pub abi: String,
    pub dispute: Option<DisputeArtifacts>,
}

pub struct DisputeArtifacts {
    pub address: String,
    pub script_hash: String,
    pub redeem_script: String,
    pub abi: String,
}

impl Covenant {
    /// Compile the escrow from the signed terms and the customer's refund address.
    pub fn compile(
        intent: &PaymentIntent,
        refund_address: &str,
        engagement: Option<&EvaluatorEngagement>,
        panel: &[Bytes32],
        threshold: u32,
    ) -> laravel::Result<Self> {
        let terms = match Params::of(intent, refund_address, engagement, panel, threshold)? {
            Params::V2(params) => Terms::V2 {
                escrow: escrow_v2::compile_escrow_v2(&params).invalid()?,
                params,
            },
            Params::V3(params) => Terms::V3 {
                contracts: escrow_v3::compile_escrow_v3(&params).invalid()?,
                params,
            },
        };

        Ok(Self {
            terms,
            prefix: kasway_covenant::network_prefix(&intent.network).invalid()?,
        })
    }

    /// Rebuild a finalized escrow from its stored scripts, and refuse any that don't match its address.
    pub fn stored(intent: &PaymentIntent, engagement: Option<&EvaluatorEngagement>) -> laravel::Result<Self> {
        let refund_address = intent.refund_address.as_deref().ok_or_else(not_finalized)?;
        let threshold = intent.arbiter_threshold.unsigned_abs();
        let escrow = contract(intent.redeem_script.as_deref(), intent.abi.as_deref())?;

        let terms = match Params::of(intent, refund_address, engagement, &intent.arbiter_panel, threshold)? {
            Params::V2(params) => Terms::V2 { params, escrow },
            Params::V3(params) => {
                let dispute = contract(intent.dispute_redeem_script.as_deref(), intent.dispute_abi.as_deref())?;

                Terms::V3 {
                    params,
                    contracts: EscrowV3Contracts { escrow, dispute },
                }
            }
        };
        let covenant = Self {
            terms,
            prefix: kasway_covenant::network_prefix(&intent.network).invalid()?,
        };
        let artifacts = covenant.artifacts()?;
        let dispute_address = artifacts.dispute.map(|dispute| dispute.address);

        if intent.covenant_address.as_ref() != Some(&artifacts.address) || intent.dispute_address != dispute_address {
            return Err(laravel::Error::msg(
                "the stored covenant address doesn't match its scripts",
            ));
        }

        Ok(covenant)
    }

    pub fn artifacts(&self) -> laravel::Result<Artifacts> {
        let escrow = self.escrow();

        Ok(Artifacts {
            address: self.address(escrow)?,
            script_hash: hex::encode(kasway_covenant::covenant_script_hash(escrow)),
            redeem_script: hex::encode(&escrow.bytecode),
            abi: escrow.abi_json().invalid()?,
            dispute: match &self.terms {
                Terms::V2 { .. } => None,
                Terms::V3 {
                    contracts: EscrowV3Contracts { dispute, .. },
                    ..
                } => Some(DisputeArtifacts {
                    address: self.address(dispute)?,
                    script_hash: hex::encode(kasway_covenant::covenant_script_hash(dispute)),
                    redeem_script: hex::encode(&dispute.bytecode),
                    abi: dispute.abi_json().invalid()?,
                }),
            },
        })
    }

    /// Everything locked in the escrow, in sompi.
    pub fn total(&self) -> u64 {
        match &self.terms {
            Terms::V2 { params, .. } => params.gross_amount,
            Terms::V3 { params, .. } => params.dispute.gross_amount + params.dispute.evaluator_fee,
        }
    }

    /// When the dispute window closes, in milliseconds.
    pub fn dispute_deadline(&self) -> Option<u64> {
        match &self.terms {
            Terms::V2 { .. } => None,
            Terms::V3 { params, .. } => Some(params.dispute_deadline),
        }
    }

    pub fn merchant_address(&self) -> String {
        let merchant = match &self.terms {
            Terms::V2 { params, .. } => &params.merchant,
            Terms::V3 { params, .. } => &params.dispute.merchant,
        };

        merchant.address().to_string()
    }

    pub fn customer_address(&self) -> String {
        let customer = match &self.terms {
            Terms::V2 { params, .. } => &params.customer_refund,
            Terms::V3 { params, .. } => &params.dispute.customer_refund,
        };

        customer.address().to_string()
    }

    /// The arbiter panel and how many of them must sign, for escrows without an evaluator.
    pub fn arbiters(&self) -> laravel::Result<(usize, u32)> {
        match &self.terms {
            Terms::V2 { params, .. } => Ok((params.arbiter_panel.len(), params.arbiter_threshold)),
            Terms::V3 { .. } => laravel::abort!(422, "This escrow is decided by its chosen evaluator."),
        }
    }

    /// Build the transaction for a spend. The same node state always gives the same
    /// transaction, so a signer's draft and their submission match.
    pub async fn draft(&self, node: &dyn KaspaNode, spend: &Spend) -> laravel::Result<Draft> {
        let settings = laravel::config().section::<kasway::Covenant>().clone();
        let disputed = matches!(spend, Spend::Decide { .. } | Spend::SettleDispute { .. });
        let source = match (&self.terms, disputed) {
            (Terms::V3 { contracts, .. }, true) => self.address(&contracts.dispute)?,
            _ => self.address(self.escrow())?,
        };
        let keeper = settings
            .keeper_secret
            .map(|secret| KeeperKey::from_secret_bytes(&secret.0))
            .transpose()
            .invalid()?;

        let fee_payer = match spend {
            Spend::Release { .. } => match &keeper {
                Some(keeper) => keeper.address(self.prefix).to_string(),
                None => laravel::abort!(503, "No key is configured to pay the network fee."),
            },
            Spend::Refund { fee_payer }
            | Spend::Settle { fee_payer, .. }
            | Spend::OpenDispute { fee_payer }
            | Spend::Decide { fee_payer, .. }
            | Spend::SettleDispute { fee_payer, .. } => fee_payer.clone(),
        };

        let (escrowed, spendable) = tokio::try_join!(node.unspent(&source), node.unspent(&fee_payer))?;
        let fee = settings.miner_fee_sompi;

        let Some(escrowed) = escrowed
            .iter()
            .filter_map(Unspent::utxo)
            .find(|utxo| utxo.value == self.total())
        else {
            laravel::abort!(409, "The escrowed funds can't be found on-chain.");
        };
        let Some(fee_utxo) = fee_utxo(spendable, fee) else {
            laravel::abort!(422, "The fee payer {fee_payer} needs an unspent output above 1 KAS.");
        };

        let payer = Destination::parse(&fee_payer).invalid()?;
        let transaction = self.transaction(spend, &escrowed, &fee_utxo, fee, keeper.as_ref(), &payer)?;

        Ok(Draft {
            transaction,
            release: matches!(spend, Spend::Decide { release: true, .. }),
        })
    }

    fn transaction(
        &self,
        spend: &Spend,
        escrowed: &Utxo,
        fee_utxo: &Utxo,
        fee: u64,
        keeper: Option<&KeeperKey>,
        payer: &Destination,
    ) -> laravel::Result<Transaction> {
        let payer = payer.address();

        let transaction = match (&self.terms, spend, keeper) {
            (Terms::V2 { params, escrow }, Spend::Release { captured }, Some(keeper)) => {
                let lock_time = if *captured { params.capture_time } else { 0 };

                Transaction::V2Release(
                    escrow_v2::prepare_release(escrow, params, escrowed, fee_utxo, fee, keeper, self.prefix, lock_time)
                        .invalid()?,
                )
            }
            (Terms::V2 { params, escrow }, Spend::Refund { .. }, _) => Transaction::V2Refund(
                escrow_v2::prepare_refund_by_arbiter(escrow, params, escrowed, fee_utxo, fee, payer).invalid()?,
            ),
            (Terms::V2 { escrow, .. }, Spend::Settle { split, .. }, _) => Transaction::V2Settlement(
                escrow_v2::prepare_settlement(escrow, &self.split(split)?, escrowed, fee_utxo, fee, payer).invalid()?,
            ),
            (Terms::V3 { params, contracts }, Spend::Release { captured }, Some(keeper)) => {
                let lock_time = if *captured { params.capture_time } else { 0 };

                Transaction::V3(
                    escrow_v3::prepare_release(
                        contracts,
                        params,
                        escrowed,
                        fee_utxo,
                        fee,
                        keeper,
                        self.prefix,
                        lock_time,
                    )
                    .invalid()?,
                )
            }
            (Terms::V3 { params, contracts }, Spend::OpenDispute { .. }, _) => Transaction::V3(
                escrow_v3::prepare_open_dispute(contracts, params, escrowed, fee_utxo, fee, payer).invalid()?,
            ),
            (Terms::V3 { params, contracts }, Spend::Decide { release, .. }, _) => Transaction::V3(
                escrow_v3::prepare_evaluator_decision(
                    contracts,
                    &params.dispute,
                    *release,
                    escrowed,
                    fee_utxo,
                    fee,
                    payer,
                )
                .invalid()?,
            ),
            (Terms::V3 { contracts, .. }, Spend::SettleDispute { split, .. }, _) => Transaction::V3(
                escrow_v3::prepare_dispute_settlement(contracts, &self.split(split)?, escrowed, fee_utxo, fee, payer)
                    .invalid()?,
            ),
            _ => laravel::abort!(422, "This escrow can't be settled that way."),
        };

        Ok(transaction)
    }

    /// Sign a draft with its authority and return the transaction to broadcast.
    pub fn authorize(&self, draft: Draft, authority: &Authority) -> laravel::Result<Value> {
        use escrow_v2::{EP_RELEASE_CAPTURED, EP_RELEASE_CONFIRMED};

        let spend = match (&self.terms, draft.transaction, authority) {
            (Terms::V2 { escrow, .. }, Transaction::V2Release(draft), Authority::Captured) => {
                escrow_v2::complete_release(escrow, draft, EP_RELEASE_CAPTURED, None)
            }
            (Terms::V2 { escrow, .. }, Transaction::V2Release(draft), Authority::Customer(signature)) => {
                escrow_v2::complete_release(escrow, draft, EP_RELEASE_CONFIRMED, Some(signature))
            }
            (
                Terms::V2 { escrow, .. },
                Transaction::V2Release(draft),
                Authority::Arbiters {
                    signatures,
                    indexes,
                    fee: None,
                },
            ) => escrow_v2::complete_release_arbitrated(escrow, draft, signatures, indexes),
            (
                Terms::V2 { escrow, .. },
                Transaction::V2Refund(draft),
                Authority::Arbiters {
                    signatures,
                    indexes,
                    fee: Some(fee),
                },
            ) => escrow_v2::complete_refund_by_arbiter(escrow, draft, signatures, indexes, fee),
            (Terms::V2 { escrow, .. }, Transaction::V2Refund(draft), Authority::Merchant { signature, fee }) => {
                escrow_v2::complete_refund_by_merchant(escrow, draft, signature, fee)
            }
            (
                Terms::V2 { escrow, .. },
                Transaction::V2Settlement(draft),
                Authority::Both {
                    customer,
                    merchant,
                    fee,
                },
            ) => escrow_v2::complete_settlement(escrow, draft, customer, merchant, fee),
            (Terms::V3 { contracts, .. }, Transaction::V3(draft), Authority::Captured) => {
                escrow_v3::complete_release(contracts, draft, escrow_v3::EP_RELEASE_CAPTURED, None)
            }
            (Terms::V3 { contracts, .. }, Transaction::V3(draft), Authority::Customer(signature)) => {
                escrow_v3::complete_release(contracts, draft, escrow_v3::EP_RELEASE_CONFIRMED, Some(signature))
            }
            (Terms::V3 { contracts, .. }, Transaction::V3(draft), Authority::Participant { signature, role, fee }) => {
                escrow_v3::complete_open_dispute(contracts, draft, signature, *role, fee)
            }
            (Terms::V3 { contracts, .. }, Transaction::V3(spend), Authority::Evaluator { signature, fee }) => {
                escrow_v3::complete_evaluator_decision(contracts, spend, draft.release, signature, fee)
            }
            (
                Terms::V3 { contracts, .. },
                Transaction::V3(draft),
                Authority::Both {
                    customer,
                    merchant,
                    fee,
                },
            ) => escrow_v3::complete_dispute_settlement(contracts, draft, customer, merchant, fee),
            _ => laravel::abort!(422, "Those signatures can't authorize this settlement."),
        };

        Ok(kasway_covenant::rpc_submit_params(&spend.invalid()?))
    }

    fn escrow(&self) -> &Contract {
        match &self.terms {
            Terms::V2 { escrow, .. } => escrow,
            Terms::V3 { contracts, .. } => &contracts.escrow,
        }
    }

    fn address(&self, contract: &Contract) -> laravel::Result<String> {
        Ok(kasway_covenant::covenant_address(contract, self.prefix)
            .invalid()?
            .to_string())
    }

    fn split(&self, split: &[(String, u64)]) -> laravel::Result<Vec<(Destination, u64)>> {
        let total: u128 = split.iter().map(|(_, amount)| u128::from(*amount)).sum();

        if total != u128::from(self.total()) {
            laravel::abort!(422, "The split must add up to {} sompi (got {total}).", self.total());
        }

        split
            .iter()
            .map(|(address, amount)| Ok((Destination::parse(address).invalid()?, *amount)))
            .collect()
    }
}

impl Draft {
    /// The hashes to sign, as wallets receive them.
    pub fn to_json(&self) -> Value {
        let (covenant, fee) = match &self.transaction {
            Transaction::V2Release(draft) => (draft.covenant_sighash, None),
            Transaction::V2Refund(draft) => (draft.covenant_sighash, Some(draft.fee_sighash)),
            Transaction::V2Settlement(draft) => (draft.covenant_sighash, Some(draft.fee_sighash)),
            Transaction::V3(draft) => (draft.covenant_sighash, draft.fee_sighash),
        };

        json!({
            "covenant_sighash": hex::encode(covenant),
            "fee_sighash": fee.map(hex::encode),
            "sighash_type": "SIG_HASH_ALL",
            "algorithm": "schnorr",
        })
    }

    /// Sign with a key the app holds. Only the development arbiter does.
    pub fn sign(&self, key: &KeeperKey) -> laravel::Result<Vec<u8>> {
        let hash = match &self.transaction {
            Transaction::V2Release(draft) => &draft.covenant_sighash,
            Transaction::V2Refund(draft) => &draft.covenant_sighash,
            Transaction::V2Settlement(draft) => &draft.covenant_sighash,
            Transaction::V3(draft) => &draft.covenant_sighash,
        };

        key.sign_sighash(hash).invalid()
    }
}

enum Params {
    V2(EscrowV2Params),
    V3(EscrowV3Params),
}

impl Params {
    fn of(
        intent: &PaymentIntent,
        refund_address: &str,
        engagement: Option<&EvaluatorEngagement>,
        panel: &[Bytes32],
        threshold: u32,
    ) -> laravel::Result<Self> {
        let signed = intent.signed()?;
        let mut merchant = None;
        let mut payouts = Vec::new();

        for output in signed["outputs"].as_array().into_iter().flatten() {
            let address = output["address"].as_str().unwrap_or_default();
            let value = output["amountSompi"].as_str().and_then(|amount| amount.parse().ok());

            let Some(value) = value else {
                return Err(laravel::Error::msg("the signed intent has an output without an amount"));
            };

            if output["role"] == "merchant_net" {
                merchant = Some(Destination::parse(address).invalid()?);
            }

            payouts.push(Payout {
                destination: Destination::parse(address).invalid()?,
                value,
            });
        }

        let merchant = merchant.ok_or_else(|| laravel::Error::msg("the signed intent doesn't pay the merchant"))?;
        let customer_refund = Destination::parse(refund_address).invalid()?;
        let gross_amount = positive(intent.amount_sompi)?;
        let capture_time = positive(intent.capture_time)?;

        Ok(match (intent.covenant_version, engagement) {
            (CovenantVersion::EscrowV2, _) => Self::V2(EscrowV2Params {
                payouts,
                customer_refund,
                merchant,
                arbiter_panel: panel.iter().map(|key| key.0).collect(),
                arbiter_threshold: threshold,
                gross_amount,
                capture_time,
            }),
            (CovenantVersion::EscrowV3, Some(engagement)) => Self::V3(EscrowV3Params {
                dispute: DisputeV1Params {
                    payouts,
                    customer_refund,
                    merchant,
                    evaluator_pubkey: engagement
                        .evaluator_key
                        .parse::<Bytes32>()
                        .map_err(laravel::Error::msg)?
                        .0,
                    evaluator_reward: Destination::parse(&engagement.reward_address).invalid()?,
                    gross_amount,
                    evaluator_fee: positive(intent.evaluator_fee_sompi)?,
                },
                capture_time,
                dispute_deadline: positive(engagement.dispute_deadline.as_millisecond())?,
            }),
            (CovenantVersion::EscrowV3, None) => {
                return Err(laravel::Error::msg("the escrow has no evaluator engagement"));
            }
        })
    }
}

/// The covenant compiler rejects what a party supplied: an address, an amount, or a signature.
trait Invalid<T> {
    fn invalid(self) -> laravel::Result<T>;
}

impl<T> Invalid<T> for Result<T, CovenantError> {
    fn invalid(self) -> laravel::Result<T> {
        self.map_err(|error| laravel::Error::new(422, error))
    }
}

fn contract(redeem_script: Option<&str>, abi: Option<&str>) -> laravel::Result<Contract> {
    let (Some(redeem_script), Some(abi)) = (redeem_script, abi) else {
        return Err(not_finalized());
    };

    Contract::from_artifact(hex::decode(redeem_script)?, abi).invalid()
}

fn not_finalized() -> laravel::Error {
    laravel::Error::msg("the covenant isn't finalized")
}

fn positive(value: i64) -> laravel::Result<u64> {
    u64::try_from(value)
        .ok()
        .filter(|value| *value > 0)
        .ok_or_else(|| laravel::Error::msg("the covenant has an amount or time that isn't positive"))
}

/// The largest spendable output. Picking by size keeps the change large, and never feeds on
/// the small change earlier settlements left behind.
fn fee_utxo(mut unspent: Vec<Unspent>, fee: u64) -> Option<Utxo> {
    let floor = CHANGE_FLOOR.saturating_add_unsigned(fee);

    unspent.retain(|output| output.amount > floor);
    unspent.sort_by(|a, b| {
        b.amount
            .cmp(&a.amount)
            .then_with(|| (&a.transaction_id, a.index).cmp(&(&b.transaction_id, b.index)))
    });

    unspent.first().and_then(Unspent::utxo)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unspent(id: u8, amount: i64) -> Unspent {
        Unspent {
            transaction_id: hex::encode([id; 32]),
            index: 0,
            amount,
            block_daa_score: None,
        }
    }

    #[test]
    fn fees_come_from_the_largest_output_and_never_from_dust() {
        let picked = fee_utxo(
            vec![unspent(1, 8_000_000), unspent(9, 998_000_000), unspent(2, 200_000_000)],
            2_000_000,
        );

        assert_eq!(picked.unwrap().value, 998_000_000);
        assert!(fee_utxo(vec![unspent(1, 8_000_000)], 2_000_000).is_none());
    }

    #[test]
    fn equal_outputs_always_give_the_same_pick() {
        let (a, b) = (unspent(1, 500_000_000), unspent(2, 500_000_000));

        assert_eq!(fee_utxo(vec![a.clone(), b.clone()], 1).unwrap().transaction_id, [1; 32]);
        assert_eq!(fee_utxo(vec![b, a], 1).unwrap().transaction_id, [1; 32]);
    }
}
