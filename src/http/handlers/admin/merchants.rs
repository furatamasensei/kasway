use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::stores::store_row;
use crate::models::{Invoice, InvoiceStatus, Store, User};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Email,
    PaidVolume,
    CreatedAt,
}

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[validate(max_length(100))]
    search: Option<String>,
    #[default = Sort::CreatedAt]
    sort: Sort,
    #[default]
    ascending: bool,
    #[default = 20]
    #[validate(between(1, 100))]
    per_page: u64,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Json<Paginator<Value>>> {
    let paid = Invoice::query()
        .join("stores", Store::id.eq(Invoice::store_id))
        .filter(Store::user_id.eq(User::id) & Invoice::status.eq(InvoiceStatus::Paid));
    // Someone without sales has no sum at all, so sorting by volume first separates who sold anything.
    let (sold, volume) = (
        paid.clone().select_column(Invoice::status.min()),
        paid.select_column(Invoice::total_amount.sum()),
    );
    let (order, then) = match (filters.sort, filters.ascending) {
        (Sort::Email, true) => (User::email.asc(), User::id.asc()),
        (Sort::Email, false) => (User::email.desc(), User::id.desc()),
        (Sort::PaidVolume, true) => (sold.desc(), volume.asc()),
        (Sort::PaidVolume, false) => (sold.asc(), volume.desc()),
        (Sort::CreatedAt, true) => (User::created_at.asc(), User::id.asc()),
        (Sort::CreatedAt, false) => (User::created_at.desc(), User::id.desc()),
    };

    let merchants = User::query()
        .with_count((User::stores, User::invoices))
        .with_sum(User::paid_invoices, Invoice::total_amount)
        .with_max(User::invoices, Invoice::created_at)
        .when_some(filters.search.clone(), |query, search| {
            query.filter(User::email.contains(&search) | User::name.contains(&search))
        })
        .order_by(order)
        .order_by(then)
        .order_by(User::id.desc())
        .paginate(filters.per_page)
        .await?
        .appends(&filters)
        .map(|user| merchant_row(&user));

    Ok(Json(merchants))
}

pub async fn show(user: User) -> laravel::Result<Json<Value>> {
    let merchant = User::query()
        .with_count((User::stores, User::invoices))
        .with_sum(User::paid_invoices, Invoice::total_amount)
        .with_max(User::invoices, Invoice::created_at)
        .find_or_fail(user.id)
        .await?;
    let stores = user
        .stores()
        .with(Store::user)
        .with_count(Store::invoices)
        .with_sum(Store::paid_invoices, Invoice::total_amount)
        .order_by(Store::id)
        .get()
        .await?;

    Ok(Json(json!({
        "merchant": merchant_row(&merchant),
        "stores": stores.iter().map(store_row).collect::<Vec<_>>(),
        "recent_invoices": user.invoices().latest(Invoice::created_at).limit(5).get().await?,
    })))
}

fn merchant_row(user: &User) -> Value {
    json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "onboarded": user.onboarded,
        "created_at": user.created_at,
        "store_count": user.stores.count(),
        "invoice_count": user.invoices.count(),
        "paid_volume": user.paid_invoices.sum(Invoice::total_amount),
        "last_invoice_at": user.invoices.max(Invoice::created_at),
    })
}
