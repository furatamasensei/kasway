use laravel::db::col;
use laravel::http::Created;
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{FeeDelegation, LinkStatus, PaymentLink, Store};
use crate::support;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Amount,
    Title,
    CreatedAt,
}

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    status: Option<LinkStatus>,
    #[validate(max_length(100))]
    search: Option<String>,
    sort: Option<Sort>,
    #[default]
    ascending: bool,
    #[default = 10]
    #[validate(between(1, 100))]
    per_page: u64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewLink {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, min_value(1))]
    amount: i64,
    fee_delegation: Option<FeeDelegation>,
    #[transform(uppercase)]
    #[validate(min_length(2), max_length(2))]
    country_code: Option<String>,
    metadata: Option<Value>,
}

#[laravel::input(fills = PaymentLink)]
#[validate(authenticated)]
pub struct EditLink {
    #[validate(required)]
    status: LinkStatus,
}

pub async fn index(store: Store, Query(filters): Query<Filters>) -> laravel::Result<Json<Paginator<PaymentLink>>> {
    let column = match filters.sort {
        Some(Sort::Amount) => col("amount"),
        Some(Sort::Title) => col("title"),
        Some(Sort::CreatedAt) | None => col("created_at"),
    };

    let links = store
        .payment_links()
        .with_count(PaymentLink::invoices)
        .filter(PaymentLink::status.eq_if_some(filters.status))
        .when_some(filters.search.clone(), |query, search| {
            query.filter(PaymentLink::title.contains(&search) | PaymentLink::public_id.contains(&search))
        })
        .order_by(if filters.ascending { column.asc() } else { column.desc() })
        .order_by(PaymentLink::id.desc())
        .paginate(filters.per_page)
        .await?
        .appends(&filters);

    Ok(Json(links))
}

pub async fn store(store: Store, Valid(input): Valid<NewLink>) -> laravel::Result<Created<PaymentLink>> {
    store.ensure_takes_payments()?;

    let link = create!(PaymentLink {
        store: &store,
        public_id: support::public_id("plink", 16),
        title: input.title,
        amount: input.amount,
        fee_delegation: input.fee_delegation.unwrap_or(FeeDelegation::MerchantSubsidized),
        country_code: input.country_code,
        metadata: input.metadata,
    })
    .await?;

    Ok(Created(link))
}

pub async fn show(mut payment_link: PaymentLink) -> laravel::Result<Json<PaymentLink>> {
    payment_link.load_count(PaymentLink::invoices).await?;

    Ok(Json(payment_link))
}

/// Turn a link off, or back on.
pub async fn update(
    mut payment_link: PaymentLink,
    Valid(input): Valid<EditLink>,
) -> laravel::Result<Json<PaymentLink>> {
    update!(payment_link { ..input }).await?;

    Ok(Json(payment_link))
}
