use laravel::http::NoContent;
use laravel::prelude::*;
use serde_json::{Value, json};

use super::invoices::details;
use crate::actions::{intents, subscriptions};
use crate::models::Subscription;

/// A subscription as the customer's wallet sees it.
///
/// Renewing is up to the wallet: it pays the current invoice like any other, after its own checks.
pub async fn show(mut subscription: Subscription) -> laravel::Result<Json<Value>> {
    subscription.load(Subscription::latest_invoice).await?;

    let invoice = match subscription.latest_invoice.as_ref() {
        Some(invoice) => Some(details(invoice.id).await?),
        None => None,
    };

    Ok(Json(json!({
        "public_id": subscription.public_id,
        "status": subscription.status,
        "plan": subscription.plan_snapshot,
        "auto_renew_authority": "wallet_local",
        "payment_window_seconds": intents::PAYMENT_WINDOW_SECONDS,
        "current_period_start": subscription.current_period_start,
        "current_period_end": subscription.current_period_end,
        "next_billing_at": subscription.next_billing_at,
        "current_invoice": invoice,
    })))
}

/// The signed terms of the latest invoice.
pub async fn intent(mut subscription: Subscription) -> laravel::Result<Json<Value>> {
    subscription.load(Subscription::latest_invoice).await?;

    let invoice = subscription.latest_invoice.as_ref().or_abort(404)?;

    Ok(Json(intents::fetch(invoice).await?))
}

/// Stop future invoices. There are no prepaid funds to return.
pub async fn destroy(mut subscription: Subscription) -> laravel::Result<NoContent> {
    subscriptions::cancel(&mut subscription).await?;

    Ok(NoContent)
}
