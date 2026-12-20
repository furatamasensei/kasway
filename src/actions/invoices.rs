use laravel::db;
use laravel::model::{create, update};
use laravel::time::{Dates, Timestamp};
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::{intents, webhooks};
use crate::config::kasway::{self, Payments};
use crate::models::{
    ConfirmationPolicy, CovenantState, CycleStatus, EngagementStatus, EvaluatorEngagement, FeeDelegation, IntentStatus,
    Invoice, InvoiceItem, InvoiceStatus, ObservationStatus, PaymentIntent, SettlementMode, Store, Subscription,
    SubscriptionCycle, WebhookEventType,
};
use crate::support::{self, fees};

pub struct NewInvoice {
    pub external_id: Option<String>,
    pub items: Vec<NewItem>,
    pub fee_delegation: FeeDelegation,
    pub settlement_mode: SettlementMode,
    pub country_code: Option<String>,
    pub metadata: Option<Value>,
    pub expires_at: Option<Timestamp>,
    pub payment_link_id: Option<u64>,
    pub subscription_cycle: Option<SubscriptionCycle>,
}

#[laravel::input]
#[derive(Clone, Debug)]
pub struct NewItem {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, min_value(1))]
    pub quantity: i32,
    #[validate(required, min_value(0))]
    pub unit_amount: i64,
    #[validate(url("https"), max_length(2048))]
    pub image_url: Option<String>,
}

/// Create an invoice and sign its payment intent.
pub async fn create(store: &Store, input: NewInvoice) -> laravel::Result<Invoice> {
    store.ensure_takes_payments()?;

    let config = laravel::config();
    let payments = config.section::<Payments>();
    let too_large = || laravel::abort(422);

    let mut subtotal = 0_i64;

    for item in &input.items {
        let total = item
            .unit_amount
            .checked_mul(item.quantity.into())
            .ok_or_else(too_large)?;
        subtotal = subtotal.checked_add(total).ok_or_else(too_large)?;
    }

    let total = match input.fee_delegation {
        FeeDelegation::MerchantSubsidized => subtotal,
        FeeDelegation::CustomerPays => fees::total_with_fee(subtotal, payments)?,
    };

    // Whole milliseconds, because that is what the signed intent can say.
    let now = laravel::now().timestamp().as_millisecond();
    let latest = now + intents::PAYMENT_WINDOW_SECONDS * 1000;
    let expires_at = input.expires_at.map_or(latest, |at| at.as_millisecond().min(latest));
    let subscription_id = input.subscription_cycle.as_ref().map(|cycle| cycle.subscription_id);

    let invoice = db::transaction(async |_| {
        let invoice = create!(Invoice {
            store,
            payment_link_id: input.payment_link_id,
            subscription_id,
            subscription_cycle_id: input.subscription_cycle.as_ref().map(|cycle| cycle.id),
            public_id: support::public_id("inv", 16),
            external_id: &input.external_id,
            network: &payments.network,
            asset: kasway::ASSET,
            payment_reference: support::public_id("payref", 16),
            fee_delegation: input.fee_delegation,
            settlement_mode: input.settlement_mode,
            subtotal_amount: subtotal,
            service_fee_amount: total - subtotal,
            total_amount: total,
            country_code: &input.country_code,
            metadata: &input.metadata,
            expires_at: Timestamp::from_millisecond(expires_at)?,
        })
        .await?;

        for item in &input.items {
            create!(InvoiceItem {
                invoice: &invoice,
                name: &item.name,
                quantity: item.quantity,
                unit_amount: item.unit_amount,
                total_amount: item.unit_amount * i64::from(item.quantity),
                image_url: &item.image_url,
            })
            .await?;
        }

        let invoice = Invoice::query().with(Invoice::items).find_or_fail(invoice.id).await?;

        intents::mint(store, &invoice).await?;
        webhooks::emit_invoice(WebhookEventType::InvoiceCreated, invoice.id, Value::Null).await?;

        Ok(invoice)
    })
    .await?;

    Invoice::query()
        .with(Invoice::items)
        .with(Invoice::payment_intent)
        .find_or_fail(invoice.id)
        .await
}

/// Expire an invoice whose payment window closed. A transaction handed over in time keeps it open.
pub async fn expire_if_due(invoice_id: u64) -> laravel::Result<bool> {
    db::transaction(async |_| {
        let mut invoice = Invoice::query().lock_for_update().find_or_fail(invoice_id).await?;

        if invoice.status != InvoiceStatus::Open || !invoice.expires_at.is_past() {
            return Ok(false);
        }

        let intent = PaymentIntent::first_where(PaymentIntent::invoice_id.eq(invoice.id)).await?;

        if intent
            .as_ref()
            .is_some_and(|intent| intent.submitted_in_time() && intent.status != IntentStatus::Failed)
        {
            return Ok(false);
        }

        update!(invoice {
            status: InvoiceStatus::Expired
        })
        .await?;

        if let Some(mut intent) = intent.filter(|intent| intent.tx_id.is_none()) {
            update!(intent {
                status: IntentStatus::Expired,
                covenant_state: CovenantState::Expired,
                failure_reason: "payment_window_expired",
            })
            .await?;
        }

        if let Some(cycle_id) = invoice.subscription_cycle_id {
            mark_past_due(cycle_id).await?;
        }

        webhooks::emit_invoice(WebhookEventType::InvoiceExpired, invoice.id, Value::Null).await?;

        Ok(true)
    })
    .await
}

async fn mark_past_due(cycle_id: u64) -> laravel::Result<()> {
    let mut cycle = SubscriptionCycle::query()
        .with(SubscriptionCycle::subscription)
        .find_or_fail(cycle_id)
        .await?;

    if cycle.status != CycleStatus::Paid {
        update!(cycle {
            status: CycleStatus::PastDue,
            past_due_at: laravel::now()
        })
        .await?;

        let subscription = &*cycle.subscription;
        webhooks::emit(
            subscription.store_id,
            WebhookEventType::SubscriptionPastDue,
            "subscription",
            &subscription.public_id,
            subscription,
        )
        .await?;
    }

    Ok(())
}

pub async fn cancel(invoice_id: u64) -> laravel::Result<()> {
    expire_if_due(invoice_id).await?;

    db::transaction(async |_| {
        let mut invoice = Invoice::query().lock_for_update().find_or_fail(invoice_id).await?;
        let intent = intents::find(invoice.id).await?;

        if invoice.status != InvoiceStatus::Open {
            laravel::abort!(422, "Only open invoices can be cancelled.");
        }

        if intent.tx_id.is_some() && intent.status != IntentStatus::Failed {
            laravel::abort!(422, "This invoice already has a payment on its way.");
        }

        update!(invoice {
            status: InvoiceStatus::Cancelled,
            cancelled_at: laravel::now()
        })
        .await?;

        webhooks::emit_invoice(WebhookEventType::InvoiceCancelled, invoice.id, Value::Null).await
    })
    .await
}

/// Close an invoice after its escrow was spent on-chain.
pub async fn settle(
    intent_id: u64,
    state: CovenantState,
    invoice_status: InvoiceStatus,
    tx_id: &str,
) -> laravel::Result<()> {
    let intent = PaymentIntent::find_or_fail(intent_id).await?;
    let invoice_id = intent.invoice_id;
    let paid = invoice_status == InvoiceStatus::Paid;

    db::transaction(async |_| {
        let mut intent = PaymentIntent::find_or_fail(intent_id).await?;
        let mut invoice = Invoice::query().lock_for_update().find_or_fail(invoice_id).await?;
        let now = laravel::now();

        update!(intent {
            covenant_state: state,
            status: IntentStatus::Settled,
            settlement_tx_id: tx_id,
            settled_at: &now,
        })
        .await?;
        update!(invoice { status: invoice_status }).await?;

        if let Some(engagement_id) = intent.engagement_id {
            update!(EvaluatorEngagement::query().filter(EvaluatorEngagement::id.eq(engagement_id)) {
                status: EngagementStatus::Settled,
            })
            .await?;
        }

        if !paid {
            return Ok(());
        }

        update!(invoice { paid_at: &now }).await?;

        if let (Some(cycle_id), Some(subscription_id)) = (invoice.subscription_cycle_id, invoice.subscription_id) {
            update!(SubscriptionCycle::query().filter(SubscriptionCycle::id.eq(cycle_id)) {
                status: CycleStatus::Paid,
                past_due_at: None,
            })
            .await?;

            let subscription = Subscription::find_or_fail(subscription_id).await?;
            webhooks::emit(
                subscription.store_id,
                WebhookEventType::SubscriptionInvoicePaid,
                "subscription",
                &subscription.public_id,
                json!({ "subscription": subscription, "invoice_id": invoice.public_id }),
            )
            .await?;
        }

        Ok(())
    })
    .await?;

    let event = if paid {
        WebhookEventType::InvoicePaid
    } else {
        WebhookEventType::InvoiceRefunded
    };

    // The funds already moved, so a webhook problem mustn't look like a failed settlement.
    if let Err(error) = webhooks::emit_invoice(event, invoice_id, json!({ "settlement_tx_id": tx_id })).await {
        laravel::report(error);
    }

    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentState {
    AwaitingPayment,
    Confirming,
    ReadyToSettle,
    Mismatched,
    Paid,
    Expired,
    Cancelled,
    Refunded,
}

/// What the chain says about an invoice, and what a checkout page should tell the customer.
#[derive(Debug, Serialize)]
pub struct PaymentSummary {
    pub state: PaymentState,
    pub observed_amount: i64,
    pub remaining_amount: i64,
    pub confirmations: i64,
    pub confirmations_required: i64,
    pub next_action: &'static str,
    pub terminal: bool,
}

/// Needs the invoice's `payment_intent.latest_observation`.
pub fn summarize(invoice: &Invoice, policy: &ConfirmationPolicy) -> PaymentSummary {
    let observation = invoice
        .payment_intent
        .as_ref()
        .and_then(|intent| intent.latest_observation.as_ref());
    let observed_amount = observation.map_or(0, |observation| observation.amount);
    let due = invoice
        .payment_intent
        .as_ref()
        .map_or(invoice.total_amount, PaymentIntent::funding_sompi);

    let state = match (invoice.status, observation.map(|observation| observation.status)) {
        (InvoiceStatus::Paid, _) => PaymentState::Paid,
        (InvoiceStatus::Expired, _) => PaymentState::Expired,
        (InvoiceStatus::Cancelled, _) => PaymentState::Cancelled,
        (InvoiceStatus::Refunded, _) => PaymentState::Refunded,
        (InvoiceStatus::Open, None) => PaymentState::AwaitingPayment,
        (InvoiceStatus::Open, Some(ObservationStatus::Matched)) => PaymentState::Confirming,
        (InvoiceStatus::Open, Some(ObservationStatus::Settled)) => PaymentState::ReadyToSettle,
        (InvoiceStatus::Open, Some(ObservationStatus::Mismatched)) => PaymentState::Mismatched,
    };
    let (next_action, terminal) = match state {
        PaymentState::AwaitingPayment => ("open_kpr1_wallet", false),
        PaymentState::Confirming | PaymentState::ReadyToSettle => ("wait_for_kpr1_verification", false),
        PaymentState::Mismatched => ("contact_merchant", false),
        PaymentState::Paid => ("show_receipt", true),
        PaymentState::Refunded => ("show_refund", true),
        PaymentState::Expired | PaymentState::Cancelled => ("contact_merchant", true),
    };

    PaymentSummary {
        state,
        observed_amount,
        remaining_amount: (due - observed_amount).max(0),
        confirmations: observation.map_or(0, |observation| observation.confirmations),
        confirmations_required: policy.required_for(invoice.total_amount),
        next_action,
        terminal,
    }
}
