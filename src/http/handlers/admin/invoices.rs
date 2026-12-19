use laravel::db::col;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::{Invoice, InvoiceStatus, PaymentIntent, Store, User};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Amount,
    Status,
    CreatedAt,
}

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[validate(max_length(100))]
    search: Option<String>,
    status: Option<InvoiceStatus>,
    /// A store's public ID.
    store: Option<String>,
    merchant: Option<u64>,
    #[default = Sort::CreatedAt]
    sort: Sort,
    #[default]
    ascending: bool,
    #[default = 20]
    #[validate(between(1, 100))]
    per_page: u64,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Json<Paginator<Invoice>>> {
    let column = match filters.sort {
        Sort::Amount => col("total_amount"),
        Sort::Status => col("status"),
        Sort::CreatedAt => col("created_at"),
    };

    let invoices = Invoice::query()
        .with(Invoice::store.with(Store::user))
        .filter(Invoice::status.eq_if_some(filters.status))
        .when_some(filters.store.clone(), |query, store| {
            query.has_where(Invoice::store, Store::public_id.eq(store))
        })
        .when_some(filters.merchant, |query, merchant| {
            query.has_where(Invoice::store, Store::user_id.eq(merchant))
        })
        .when_some(filters.search.clone(), |query, search| {
            query.filter(
                Invoice::public_id.contains(&search)
                    | Invoice::external_id.contains(&search)
                    | Invoice::store.exists_where(Store::user.exists_where(User::email.contains(&search))),
            )
        })
        .order_by(if filters.ascending { column.asc() } else { column.desc() })
        .order_by(Invoice::id.desc())
        .paginate(filters.per_page)
        .await?
        .appends(&filters);

    Ok(Json(invoices))
}

pub async fn show(mut invoice: Invoice) -> laravel::Result<Json<Invoice>> {
    invoice
        .load((
            Invoice::items,
            Invoice::store.with(Store::user),
            Invoice::payment_intent.with(PaymentIntent::latest_observation),
        ))
        .await?;

    Ok(Json(invoice))
}
