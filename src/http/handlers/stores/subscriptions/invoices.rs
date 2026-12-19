use laravel::http::Created;
use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::actions::subscriptions;
use crate::models::{CycleStatus, Invoice, Subscription, SubscriptionCycle};

pub async fn index(subscription: Subscription) -> laravel::Result<Json<Paginator<Invoice>>> {
    Ok(Json(
        subscription
            .invoices()
            .with(Invoice::items)
            .order_by(Invoice::id.desc())
            .paginate(20)
            .await?,
    ))
}

/// Bill the latest period again after its invoice expired unpaid.
pub async fn store(subscription: Subscription) -> laravel::Result<Created<Invoice>> {
    let cycle = subscription
        .cycles()
        .order_by(SubscriptionCycle::id.desc())
        .first()
        .await?;

    let Some(cycle) = cycle.filter(|cycle| cycle.status == CycleStatus::PastDue) else {
        laravel::abort!(422, "Only a past-due period can be billed again.");
    };

    Ok(Created(subscriptions::invoice_cycle(cycle.id).await?))
}
