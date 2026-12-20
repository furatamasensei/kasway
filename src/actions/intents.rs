use laravel::db;
use laravel::model::{create, update};
use laravel::time::Timestamp;
use serde_json::{Value, json};
use url::{Url, form_urlencoded};

use crate::actions::invoices;
use crate::config::kasway::{Covenant as CovenantConfig, Payments};
use crate::models::{
    CovenantState, CovenantVersion, CycleStatus, EngagementStatus, IntentStatus, Invoice, InvoiceStatus, PaymentIntent,
    SettlementMode, Store, StoreSetup, SubscriptionCycle,
};
use crate::services::covenant::Covenant;
use crate::services::intent_signer::IntentSigner;
use crate::support::fees::Rates;
use crate::support::{self, Bytes32, CheckoutError, canonical};

const PROTOCOL: &str = "kpr-1";
const TEMPLATE: &str = "split_settlement";
const TEMPLATE_VERSION: &str = "v1";

/// The longest a customer may take to pay. The signed payouts are a quote, so they go stale.
pub const PAYMENT_WINDOW_SECONDS: i64 = 900;

/// Sign the terms of an invoice. Everything the customer consents to is inside the signature.
pub async fn mint(store: &Store, invoice: &Invoice) -> laravel::Result<PaymentIntent> {
    let config = laravel::config();
    let payments = config.section::<Payments>();
    let capture_window = config.section::<CovenantConfig>().capture_window_seconds;
    let signer = laravel::resolve::<IntentSigner>().await?;

    let setup = StoreSetup::first_where(StoreSetup::store_id.eq(store.id)).await?;
    let rates = Rates::resolve(setup.as_ref(), payments)?;
    let outputs = rates.outputs(invoice.total_amount)?;

    let is_direct = invoice.settlement_mode == SettlementMode::Direct;
    let public_id = support::public_id("kpr1", 16);
    let capture_at = if is_direct {
        invoice.expires_at.as_second()
    } else {
        laravel::now().timestamp().as_second() + capture_window
    };
    let domain = Url::parse(&config.app.url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned));

    let template = if is_direct {
        json!({
            "id": TEMPLATE,
            "version": TEMPLATE_VERSION,
            "kind": "direct_split",
            "status": "ready",
        })
    } else {
        json!({
            "id": TEMPLATE,
            "version": TEMPLATE_VERSION,
            "kind": "refund_window_covenant",
            "status": "pending_finalize",
        })
    };
    let settlement = if is_direct {
        json!({ "mode": "direct" })
    } else {
        json!({
            "mode": "covenant",
            "addressRequiredFromWallet": true,
            "captureWindowSeconds": capture_window,
        })
    };

    let mut terms = json!({
        "version": PROTOCOL,
        "network": invoice.network,
        "asset": invoice.asset,
        "intentId": public_id,
        "invoiceId": invoice.public_id,
        "amountSompi": invoice.total_amount.to_string(),
        "grossSompi": invoice.total_amount.to_string(),
        "expiresAt": iso(invoice.expires_at),
        "expiryTs": capture_at,
        "template": template,
        "outputs": outputs,
        "configCommitment": rates.commitment(),
        "settlement": settlement,
        "merchant": { "name": store.name, "domain": domain.unwrap_or_default() },
        "display": {
            "memo": format!("Invoice {}", invoice.public_id),
            "currencyCode": invoice.asset,
            "items": invoice
                .items
                .iter()
                .map(|item| json!({
                    "name": item.name,
                    "quantity": item.quantity,
                    "unitAmount": item.unit_amount.to_string(),
                    "totalAmount": item.total_amount.to_string(),
                    "imageUrl": item.image_url,
                }))
                .collect::<Vec<_>>(),
        },
        "paymentType": "one_time",
    });

    if !is_direct {
        terms["refund"] = json!({ "addressRequiredFromWallet": true, "captureWindowSeconds": capture_window });
    }

    if invoice.subscription_id.is_some() {
        let cycle = invoice.metadata.clone().unwrap_or_default();

        terms["paymentType"] = json!("subscription");
        terms["subscriptionId"] = cycle["subscriptionId"].clone();
        terms["subscriptionCycleId"] = cycle["subscriptionCycleId"].clone();
        terms["subscription"] = json!({
            "publicId": cycle["subscriptionId"],
            "cyclePublicId": cycle["subscriptionCycleId"],
            "intervalUnit": cycle["intervalUnit"],
            "intervalCount": cycle["intervalCount"],
            "nextBillingAt": cycle["nextBillingAt"],
            "priceChange": cycle["priceChange"],
        });
    }

    let signed = signer.sign(terms);
    let canonical_hash = canonical::hash(&signed);
    let request = format!(
        "{}/api/checkout/invoices/{}/intent",
        config.app.url.trim_end_matches('/'),
        invoice.public_id
    );
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair("request", &request)
        .append_pair("hash", &canonical_hash)
        .append_pair("network", &invoice.network)
        .append_pair("expires", &invoice.expires_at.as_second().to_string())
        .finish();

    create!(PaymentIntent {
        invoice_id: invoice.id,
        public_id,
        network: &invoice.network,
        amount_sompi: invoice.total_amount,
        settlement_mode: invoice.settlement_mode,
        covenant_state: if is_direct {
            CovenantState::AwaitingFunding
        } else {
            CovenantState::Pending
        },
        canonical_hash,
        canonical_intent: signed.to_string(),
        payment_request_uri: format!("kaspa-payment:v1?{query}"),
        expires_at: invoice.expires_at,
        capture_time: capture_at * 1000,
        arbiter_panel: Vec::<Bytes32>::new(),
    })
    .await
}

/// Hand the signed intent to a wallet, noting the first time it was read.
pub async fn fetch(invoice: &Invoice) -> laravel::Result<Value> {
    invoices::expire_if_due(invoice.id).await?;

    let mut intent = find(invoice.id).await?;

    if intent.status == IntentStatus::Created {
        update!(intent {
            status: IntentStatus::Fetched,
            fetched_at: laravel::now()
        })
        .await?;
    }

    intent.signed()
}

/// Fix the escrow to the customer's refund address and return a signed receipt.
///
/// The first wallet wins. The receipt names the address the escrow really refunds to, so a
/// second wallet can tell that the escrow isn't its own before it pays.
pub async fn finalize(invoice: &Invoice, refund_address: &str) -> laravel::Result<Value> {
    if invoices::expire_if_due(invoice.id).await? {
        return Err(CheckoutError::IntentExpired.into());
    }

    let (intent, covenant) = db::transaction(async |_| {
        let mut invoice = Invoice::query().lock_for_update().find_or_fail(invoice.id).await?;

        if invoice.status != InvoiceStatus::Open {
            return Err(CheckoutError::InvoiceNotOpen.into());
        }

        let mut intent = find(invoice.id).await?;
        if intent.settlement_mode == SettlementMode::Direct {
            laravel::abort!(409, "Direct settlement intents do not require finalization.");
        }
        let engagement = intent.engagement.clone();

        if intent.covenant_state != CovenantState::Pending {
            let covenant = Covenant::stored(&intent, engagement.as_ref())?;

            return Ok((intent, covenant));
        }

        if let Some(engagement) = engagement.as_ref() {
            let key = kasway_covenant::schnorr_pubkey_from_address(refund_address)
                .map_err(|error| laravel::Error::new(422, error))?;

            if engagement.status != EngagementStatus::Accepted {
                laravel::abort!(422, "The evaluator engagement can't be funded.");
            }

            if hex::encode(key) != engagement.customer_key {
                laravel::abort!(
                    422,
                    "The refund address isn't the customer who signed the evaluator engagement."
                );
            }
        }

        let (panel, threshold) = match intent.covenant_version {
            CovenantVersion::EscrowV2 => arbiters()?,
            CovenantVersion::EscrowV3 => (Vec::new(), 0),
        };
        let covenant = Covenant::compile(&intent, refund_address, engagement.as_ref(), &panel, threshold)?;
        let artifacts = covenant.artifacts()?;

        update!(intent {
            refund_address,
            covenant_state: CovenantState::AwaitingFunding,
            covenant_address: &artifacts.address,
            covenant_build: kasway_covenant::COVENANT_BUILD,
            script_hash: artifacts.script_hash,
            redeem_script: artifacts.redeem_script,
            abi: artifacts.abi,
            arbiter_panel: panel,
            arbiter_threshold: threshold as i32,
        })
        .await?;

        if let Some(dispute) = artifacts.dispute {
            update!(intent {
                dispute_address: dispute.address,
                dispute_script_hash: dispute.script_hash,
                dispute_redeem_script: dispute.redeem_script,
                dispute_abi: dispute.abi,
            })
            .await?;
        }

        update!(invoice {
            payment_address: artifacts.address
        })
        .await?;

        Ok((intent, covenant))
    })
    .await?;

    receipt(&intent, &covenant).await
}

async fn receipt(intent: &PaymentIntent, covenant: &Covenant) -> laravel::Result<Value> {
    let signer = laravel::resolve::<IntentSigner>().await?;

    let protocol = match intent.engagement.as_ref() {
        Some(engagement) => json!({
            "version": "escrow_v3",
            "engagementId": engagement.public_id,
            "engagementHash": engagement.hash,
            "commercialGrossSompi": intent.amount_sompi.to_string(),
            "evaluatorFeeSompi": intent.evaluator_fee_sompi.to_string(),
            "disputeDeadline": covenant.dispute_deadline(),
            "disputeCovenantAddress": intent.dispute_address,
            "disputeScriptHash": intent.dispute_script_hash,
            "redeemScript": intent.redeem_script,
            "disputeRedeemScript": intent.dispute_redeem_script,
        }),
        None => json!({ "version": "escrow_v2", "redeemScript": intent.redeem_script }),
    };

    Ok(signer.sign(json!({
        "covenantAddress": intent.covenant_address,
        "amountSompi": covenant.total().to_string(),
        "expiryTs": intent.capture_time / 1000,
        "covenantState": intent.covenant_state,
        "refundAddress": intent.refund_address,
        "protocol": protocol,
    })))
}

/// Record the transaction a wallet broadcast. `arrived_at` is when the request reached us, so a
/// payment made in time still counts when the expirer got there first.
pub async fn submit(invoice: &Invoice, tx_id: &str, arrived_at: Timestamp) -> laravel::Result<PaymentIntent> {
    let tx_id = tx_id.to_lowercase();

    if find(invoice.id).await?.expires_at < arrived_at {
        invoices::expire_if_due(invoice.id).await?;
    }

    db::transaction(async |_| {
        let mut invoice = Invoice::query()
            .with(Invoice::store)
            .lock_for_update()
            .find_or_fail(invoice.id)
            .await?;
        let mut intent = find(invoice.id).await?;

        if intent.tx_id.as_ref() == Some(&tx_id) {
            return Ok(intent);
        }

        let in_time = arrived_at <= intent.expires_at;
        let reopens = in_time && invoice.status == InvoiceStatus::Expired;

        if intent.tx_id.is_some() {
            return Err(CheckoutError::TransactionAlreadySubmitted.into());
        }

        if !in_time {
            return Err(CheckoutError::IntentExpired.into());
        }

        if invoice.status != InvoiceStatus::Open && !reopens {
            return Err(CheckoutError::InvoiceNotOpen.into());
        }

        invoice.store.ensure_takes_payments()?;

        let payable = matches!(intent.status, IntentStatus::Created | IntentStatus::Fetched) || reopens;
        let has_destination = intent.settlement_mode == SettlementMode::Direct || intent.covenant_address.is_some();

        if !payable || !has_destination {
            return Err(CheckoutError::IntentNotAcceptingPayments.into());
        }

        update!(intent {
            tx_id: &tx_id,
            status: IntentStatus::Submitted,
            submitted_at: arrived_at,
            covenant_state: CovenantState::AwaitingFunding,
            failure_reason: None,
        })
        .await?;

        if reopens {
            update!(invoice {
                status: InvoiceStatus::Open
            })
            .await?;

            if let Some(cycle_id) = invoice.subscription_cycle_id {
                update!(SubscriptionCycle::query().filter(SubscriptionCycle::id.eq(cycle_id)) {
                    status: CycleStatus::Invoiced,
                    past_due_at: None,
                })
                .await?;
            }
        }

        Ok(intent)
    })
    .await
}

pub async fn find(invoice_id: u64) -> laravel::Result<PaymentIntent> {
    let intent = PaymentIntent::query()
        .filter(PaymentIntent::invoice_id.eq(invoice_id))
        .with(PaymentIntent::engagement)
        .first()
        .await?;

    intent.ok_or_else(|| CheckoutError::IntentNotFound.into())
}

/// The arbiters who can settle an escrow without an evaluator. Only development falls back to
/// a single key of our own: production refuses to boot without an independent panel.
fn arbiters() -> laravel::Result<(Vec<Bytes32>, u32)> {
    let config = laravel::config();
    let covenant = config.section::<CovenantConfig>();
    let panel = &covenant.arbiter_panel.0;

    if !panel.is_empty() {
        return Ok((panel.clone(), covenant.arbiter_threshold.clamp(1, panel.len() as u32)));
    }

    let Some(secret) = &covenant.arbiter_secret else {
        laravel::abort!(503, "No arbiter is configured.");
    };
    let key = kasway_covenant::KeeperKey::from_secret_bytes(&secret.0)?;

    Ok((vec![Bytes32(key.x_only_pubkey())], 1))
}

fn iso(at: Timestamp) -> String {
    at.strftime("%Y-%m-%dT%H:%M:%S%.3f+00:00").to_string()
}
