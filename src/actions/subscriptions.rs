use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::actions::{intents, invoices, webhooks};
use crate::config::kasway::Payments;
use crate::models::{
    CycleStatus, FeeDelegation, Invoice, SettlementMode, Store, StoreSetup, Subscription, SubscriptionCustomer,
    SubscriptionCycle, SubscriptionPlan, SubscriptionStatus, WebhookEventType,
};
use crate::support;
use crate::support::fees::Rates;

pub struct NewSubscription {
    pub external_id: Option<String>,
    pub starts_at: Option<Timestamp>,
    pub metadata: Option<Value>,
}

/// Start a subscription, and bill its first period when it is already due.
pub async fn start(
    store: &Store,
    plan: &SubscriptionPlan,
    customer: &SubscriptionCustomer,
    input: NewSubscription,
) -> laravel::Result<Subscription> {
    store.ensure_takes_payments()?;

    // A plan the store can't charge for must not leave a subscription behind.
    let setup = StoreSetup::first_where(StoreSetup::store_id.eq(store.id)).await?;
    Rates::resolve(setup.as_ref(), laravel::config().section::<Payments>())?.outputs(plan.amount)?;

    let starts_at = input.starts_at.unwrap_or_else(|| laravel::now().timestamp());
    let snapshot = plan.snapshot();

    let subscription = create!(Subscription {
        store,
        plan,
        customer,
        public_id: support::public_id("sub", 16),
        external_id: input.external_id,
        current_period_start: starts_at,
        current_period_end: snapshot.next(starts_at),
        plan_snapshot: snapshot,
        starts_at,
        next_billing_at: starts_at,
        metadata: input.metadata,
    })
    .await?;

    emit(WebhookEventType::SubscriptionCreated, &subscription).await?;
    bill_if_due(subscription.id).await?;

    Subscription::find_or_fail(subscription.id).await
}

/// Bill one period of a due subscription. Returns whether there was one, so a subscription that
/// missed several periods can be caught up.
pub async fn bill_if_due(subscription_id: u64) -> laravel::Result<bool> {
    let cycle = db::transaction(async |_| {
        let mut subscription = Subscription::query()
            .lock_for_update()
            .find_or_fail(subscription_id)
            .await?;
        let due = subscription
            .next_billing_at
            .filter(|at| *at <= laravel::now().timestamp());

        let (Some(period_start), SubscriptionStatus::Active) = (due, subscription.status) else {
            return Ok(None);
        };
        let period_end = subscription.plan_snapshot.next(period_start);

        let cycle = create!(SubscriptionCycle {
            subscription: &subscription,
            public_id: support::public_id("cycle", 16),
            period_start,
            period_end,
            due_at: period_start,
        })
        .await?;

        update!(subscription {
            current_period_start: period_start,
            current_period_end: period_end,
            next_billing_at: period_end,
        })
        .await?;

        Ok(Some(cycle))
    })
    .await?;

    match cycle {
        Some(cycle) => invoice_cycle(cycle.id).await.map(|_| true),
        None => Ok(false),
    }
}

/// Mint the invoice of a pending or past-due cycle at the plan's current price.
pub async fn invoice_cycle(cycle_id: u64) -> laravel::Result<Invoice> {
    let (invoice, subscription, price_change) = db::transaction(async |_| {
        let mut cycle = SubscriptionCycle::query()
            .lock_for_update()
            .find_or_fail(cycle_id)
            .await?;

        if !matches!(cycle.status, CycleStatus::Pending | CycleStatus::PastDue) {
            laravel::abort!(422, "Only a pending or past-due period can be invoiced.");
        }

        let mut subscription = Subscription::query()
            .with(Subscription::plan)
            .with(Subscription::store)
            .find_or_fail(cycle.subscription_id)
            .await?;
        let plan = subscription.plan.clone();
        let attempt = cycle.attempts + 1;
        let previous = subscription.plan_snapshot.amount;
        let changed = previous != plan.amount;
        let price_change = json!({
            "changed": changed,
            "previousAmountSompi": previous.to_string(),
            "currentAmountSompi": plan.amount.to_string(),
            "noticeRequired": changed,
        });
        let window = i64::from(plan.invoice_expires_in_seconds).min(intents::PAYMENT_WINDOW_SECONDS);

        let invoice = invoices::create(
            &subscription.store,
            invoices::NewInvoice {
                external_id: Some(format!("{}:{}:{attempt}", subscription.public_id, cycle.public_id)),
                items: vec![invoices::NewItem {
                    name: plan.name.clone(),
                    quantity: 1,
                    unit_amount: plan.amount,
                    image_url: None,
                }],
                fee_delegation: FeeDelegation::MerchantSubsidized,
                settlement_mode: SettlementMode::Escrow,
                country_code: None,
                // The intent signs these values, so a wallet never learns them from an unsigned answer.
                metadata: Some(json!({
                    "source": "subscription",
                    "paymentType": "subscription",
                    "subscriptionId": subscription.public_id,
                    "subscriptionCycleId": cycle.public_id,
                    "subscriptionAttempt": attempt,
                    "intervalUnit": plan.interval_unit,
                    "intervalCount": plan.interval_count,
                    "nextBillingAt": subscription.next_billing_at.map(|at| at.to_string()),
                    "priceChange": price_change,
                })),
                expires_at: Some(laravel::now().plus(window.seconds()).timestamp()),
                payment_link_id: None,
                subscription_cycle: Some(cycle.clone()),
            },
        )
        .await?;

        update!(cycle {
            status: CycleStatus::Invoiced,
            attempts: attempt,
            past_due_at: None
        })
        .await?;
        update!(subscription {
            plan_snapshot: plan.snapshot()
        })
        .await?;

        Ok((invoice, subscription, changed.then_some(price_change)))
    })
    .await?;

    webhooks::emit_invoice(WebhookEventType::SubscriptionInvoiceCreated, invoice.id, Value::Null).await?;

    if let Some(price_change) = price_change {
        webhooks::emit(
            subscription.store_id,
            WebhookEventType::SubscriptionPriceChanged,
            "subscription",
            &subscription.public_id,
            json!({
                "subscription_id": subscription.public_id,
                "invoice_id": invoice.public_id,
                "previous_amount": price_change["previousAmountSompi"],
                "current_amount": price_change["currentAmountSompi"],
            }),
        )
        .await?;
    }

    Ok(invoice)
}

pub async fn pause(subscription: &mut Subscription) -> laravel::Result<()> {
    if subscription.status == SubscriptionStatus::Cancelled {
        laravel::abort!(422, "A cancelled subscription can't be paused.");
    }

    update!(subscription {
        status: SubscriptionStatus::Paused,
        paused_at: laravel::now()
    })
    .await?;

    emit(WebhookEventType::SubscriptionPaused, subscription).await
}

pub async fn resume(subscription: &mut Subscription) -> laravel::Result<()> {
    if subscription.status != SubscriptionStatus::Paused {
        laravel::abort!(422, "Only a paused subscription can be resumed.");
    }

    let next_billing_at = subscription
        .next_billing_at
        .unwrap_or_else(|| laravel::now().timestamp());

    update!(subscription {
        status: SubscriptionStatus::Active,
        paused_at: None,
        next_billing_at
    })
    .await?;

    emit(WebhookEventType::SubscriptionResumed, subscription).await
}

pub async fn cancel(subscription: &mut Subscription) -> laravel::Result<()> {
    if subscription.status == SubscriptionStatus::Cancelled {
        return Ok(());
    }

    update!(subscription {
        status: SubscriptionStatus::Cancelled,
        cancelled_at: laravel::now(),
        next_billing_at: None,
    })
    .await?;

    emit(WebhookEventType::SubscriptionCancelled, subscription).await
}

async fn emit(event: WebhookEventType, subscription: &Subscription) -> laravel::Result<()> {
    webhooks::emit(
        subscription.store_id,
        event,
        "subscription",
        &subscription.public_id,
        subscription,
    )
    .await?;

    Ok(())
}
