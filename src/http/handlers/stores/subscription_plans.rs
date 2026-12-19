use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::Value;

use crate::models::{IntervalUnit, PlanStatus, Store, SubscriptionPlan};
use crate::support;

#[laravel::query]
pub struct Filters {
    status: Option<PlanStatus>,
    #[default = 20]
    #[validate(between(1, 100))]
    per_page: u64,
}

#[laravel::input(fills = SubscriptionPlan)]
#[validate(authenticated)]
pub struct NewPlan {
    #[validate(
        max_length(255),
        unique(SubscriptionPlan::external_id, filter = SubscriptionPlan::store_id.eq(route::<Store>("store")))
    )]
    external_id: Option<String>,
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[validate(required, min_value(1))]
    amount: i64,
    #[validate(required)]
    interval_unit: IntervalUnit,
    #[validate(required, between(1, 365))]
    interval_count: i32,
    #[serde(default = "full_window")]
    #[validate(between(60, 900))]
    invoice_expires_in_seconds: i32,
    metadata: Option<Value>,
}

fn full_window() -> i32 {
    900
}

#[laravel::input(fills = SubscriptionPlan)]
#[validate(authenticated)]
pub struct EditPlan {
    #[validate(
        max_length(255),
        unique(
            SubscriptionPlan::external_id,
            ignore = route("subscription_plan"),
            filter = SubscriptionPlan::store_id.eq(route::<Store>("store"))
        )
    )]
    external_id: Sometimes<Option<String>>,
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    #[validate(max_length(2000))]
    description: Sometimes<Option<String>>,
    #[validate(required, min_value(1))]
    amount: Sometimes<i64>,
    #[validate(required)]
    interval_unit: Sometimes<IntervalUnit>,
    #[validate(required, between(1, 365))]
    interval_count: Sometimes<i32>,
    #[validate(required, between(60, 900))]
    invoice_expires_in_seconds: Sometimes<i32>,
    metadata: Sometimes<Option<Value>>,
}

pub async fn index(store: Store, Query(filters): Query<Filters>) -> laravel::Result<Json<Paginator<SubscriptionPlan>>> {
    let plans = store
        .subscription_plans()
        .filter(SubscriptionPlan::status.eq_if_some(filters.status))
        .order_by(SubscriptionPlan::id.desc())
        .paginate(filters.per_page)
        .await?
        .with_query_string();

    Ok(Json(plans))
}

pub async fn store(store: Store, Valid(input): Valid<NewPlan>) -> laravel::Result<Created<SubscriptionPlan>> {
    store.ensure_takes_payments()?;

    let plan = create!(SubscriptionPlan {
        store: &store,
        public_id: support::public_id("plan", 16),
        ..input
    })
    .await?;

    Ok(Created(plan))
}

pub async fn show(subscription_plan: SubscriptionPlan) -> Json<SubscriptionPlan> {
    Json(subscription_plan)
}

/// Change a plan. Subscribers see a new price on their next invoice, which the wallet shows them first.
pub async fn update(
    mut subscription_plan: SubscriptionPlan,
    Valid(input): Valid<EditPlan>,
) -> laravel::Result<Json<SubscriptionPlan>> {
    if subscription_plan.status == PlanStatus::Archived {
        laravel::abort!(422, "An archived plan can't be changed.");
    }

    update!(subscription_plan { ..input }).await?;

    Ok(Json(subscription_plan))
}

/// Archive a plan. Nobody new can subscribe, and current subscriptions continue.
pub async fn destroy(mut subscription_plan: SubscriptionPlan) -> laravel::Result<NoContent> {
    if subscription_plan.status == PlanStatus::Active {
        update!(subscription_plan {
            status: PlanStatus::Archived,
            archived_at: laravel::now()
        })
        .await?;
    }

    Ok(NoContent)
}
