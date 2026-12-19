use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{Invoice, InvoiceStatus, Store, StoreStatus, User};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Name,
    PaidVolume,
    CreatedAt,
}

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[validate(max_length(100))]
    search: Option<String>,
    status: Option<StoreStatus>,
    merchant: Option<u64>,
    #[default = Sort::CreatedAt]
    sort: Sort,
    #[default]
    ascending: bool,
    #[default = 20]
    #[validate(between(1, 100))]
    per_page: u64,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Json<Paginator<Value>>> {
    let paid = Invoice::query().filter(Invoice::store_id.eq(Store::id) & Invoice::status.eq(InvoiceStatus::Paid));
    // Someone without sales has no sum at all, so sorting by volume first separates who sold anything.
    let (sold, volume) = (
        paid.clone().select_column(Invoice::status.min()),
        paid.select_column(Invoice::total_amount.sum()),
    );
    let (order, then) = match (filters.sort, filters.ascending) {
        (Sort::Name, true) => (Store::name.asc(), Store::id.asc()),
        (Sort::Name, false) => (Store::name.desc(), Store::id.desc()),
        (Sort::PaidVolume, true) => (sold.desc(), volume.asc()),
        (Sort::PaidVolume, false) => (sold.asc(), volume.desc()),
        (Sort::CreatedAt, true) => (Store::created_at.asc(), Store::id.asc()),
        (Sort::CreatedAt, false) => (Store::created_at.desc(), Store::id.desc()),
    };

    let stores = Store::query()
        .with(Store::user)
        .with_count(Store::invoices)
        .with_sum(Store::paid_invoices, Invoice::total_amount)
        .filter(Store::status.eq_if_some(filters.status))
        .filter(Store::user_id.eq_if_some(filters.merchant))
        .when_some(filters.search.clone(), |query, search| {
            query.filter(
                Store::name.contains(&search)
                    | Store::public_id.contains(&search)
                    | Store::user.exists_where(User::email.contains(&search)),
            )
        })
        .order_by(order)
        .order_by(then)
        .order_by(Store::id.desc())
        .paginate(filters.per_page)
        .await?
        .appends(&filters)
        .map(|store| store_row(&store));

    Ok(Json(stores))
}

pub async fn show(store: Store) -> laravel::Result<Json<Value>> {
    let store = Store::query()
        .with((Store::user, Store::setup))
        .with_count(Store::invoices)
        .with_sum(Store::paid_invoices, Invoice::total_amount)
        .find_or_fail(store.id)
        .await?;
    let setup = store.setup.as_ref();

    Ok(Json(json!({
        "store": store_row(&store),
        "setup": {
            "payout_configured": setup.is_some_and(|setup| setup.main_address.is_some()),
            "redirect_url": setup.and_then(|setup| setup.redirect_url.as_ref()),
            "webhook_url": setup.and_then(|setup| setup.webhook_url.as_ref()),
        },
        "recent_invoices": store.invoices().latest(Invoice::created_at).limit(5).get().await?,
    })))
}

/// Needs the store's `user`, its invoice count, and its paid volume.
pub(super) fn store_row(store: &Store) -> Value {
    json!({
        "public_id": store.public_id,
        "name": store.name,
        "slug": store.slug,
        "status": store.status,
        "included": store.included,
        "created_at": store.created_at,
        "owner": { "id": store.user.id, "name": store.user.name, "email": store.user.email },
        "invoice_count": store.invoices.count(),
        "paid_volume": store.paid_invoices.sum(Invoice::total_amount),
    })
}
