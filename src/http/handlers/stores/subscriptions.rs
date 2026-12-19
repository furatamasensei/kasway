use laravel::http::Created;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde_json::Value;

use super::subscription_customers::{self, NewCustomer};
use crate::actions::subscriptions::{self, NewSubscription};
use crate::models::{
    PlanStatus, Store, Subscription, SubscriptionCustomer, SubscriptionCycle, SubscriptionPlan, SubscriptionStatus,
};

pub mod invoices;

#[laravel::query]
pub struct Filters {
    status: Option<SubscriptionStatus>,
    #[default = 20]
    #[validate(between(1, 100))]
    per_page: u64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Subscribe {
    #[validate(
        max_length(255),
        unique(Subscription::external_id, filter = Subscription::store_id.eq(route::<Store>("store")))
    )]
    external_id: Option<String>,
    #[validate(required)]
    plan: String,
    /// An existing customer. Send `new_customer` instead to create one.
    customer: Option<String>,
    new_customer: Option<NewCustomer>,
    starts_at: Option<Timestamp>,
    metadata: Option<Value>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditSubscription {
    #[validate(
        required,
        one_of([SubscriptionStatus::Active, SubscriptionStatus::Paused, SubscriptionStatus::Cancelled])
    )]
    status: SubscriptionStatus,
}

pub async fn index(store: Store, Query(filters): Query<Filters>) -> laravel::Result<Json<Paginator<Subscription>>> {
    let subscriptions = store
        .subscriptions()
        .with(Subscription::customer)
        .filter(Subscription::status.eq_if_some(filters.status))
        .order_by(Subscription::id.desc())
        .paginate(filters.per_page)
        .await?
        .with_query_string();

    Ok(Json(subscriptions))
}

pub async fn store(store: Store, Valid(input): Valid<Subscribe>) -> laravel::Result<Created<Subscription>> {
    let plan = store
        .subscription_plans()
        .filter(SubscriptionPlan::public_id.eq(&input.plan))
        .filter(SubscriptionPlan::status.eq(PlanStatus::Active))
        .first()
        .await?;

    let Some(plan) = plan else {
        invalid!(plan => "The store has no active plan with that ID.");
    };

    let customer = match (input.customer, input.new_customer) {
        (Some(public_id), None) => {
            store
                .subscription_customers()
                .filter(SubscriptionCustomer::public_id.eq(public_id))
                .first_or_fail()
                .await?
        }
        (None, Some(customer)) => subscription_customers::add(&store, customer).await?,
        _ => invalid!(customer => "Send either an existing customer or a new one."),
    };

    let subscription = subscriptions::start(
        &store,
        &plan,
        &customer,
        NewSubscription {
            external_id: input.external_id,
            starts_at: input.starts_at,
            metadata: input.metadata,
        },
    )
    .await?;

    Ok(Created(details(subscription.id).await?))
}

pub async fn show(subscription: Subscription) -> laravel::Result<Json<Subscription>> {
    Ok(Json(details(subscription.id).await?))
}

/// Pause, resume, or cancel a subscription.
pub async fn update(
    mut subscription: Subscription,
    Valid(input): Valid<EditSubscription>,
) -> laravel::Result<Json<Subscription>> {
    match input.status {
        SubscriptionStatus::Paused => subscriptions::pause(&mut subscription).await?,
        SubscriptionStatus::Cancelled => subscriptions::cancel(&mut subscription).await?,
        _ => subscriptions::resume(&mut subscription).await?,
    }

    Ok(Json(details(subscription.id).await?))
}

/// A subscription with its customer and its 20 latest periods.
async fn details(id: u64) -> laravel::Result<Subscription> {
    Subscription::query()
        .with(Subscription::customer)
        .with(
            Subscription::cycles
                .query(|cycles| cycles.order_by(SubscriptionCycle::id.desc()).limit(20))
                .with(SubscriptionCycle::invoices),
        )
        .find_or_fail(id)
        .await
}
