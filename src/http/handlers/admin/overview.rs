use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{CaseState, DisputeCase, Invoice, InvoiceStatus, Store, StoreStatus, User};

pub async fn show() -> laravel::Result<Json<Value>> {
    let month_ago = laravel::now().minus(30.days());

    Ok(Json(json!({
        "merchants": User::query().count().await?,
        "stores": Store::query().count().await?,
        "active_stores": Store::query().filter(Store::status.eq(StoreStatus::Active)).count().await?,
        "open_invoices": Invoice::query().filter(Invoice::status.eq(InvoiceStatus::Open)).count().await?,
        "paid_volume_30d": Invoice::query()
            .filter(Invoice::status.eq(InvoiceStatus::Paid) & Invoice::paid_at.ge(month_ago))
            .sum::<i64>(Invoice::total_amount)
            .await?
            .unwrap_or(0),
        "open_disputes": DisputeCase::query().filter(DisputeCase::state.ne(CaseState::Settled)).count().await?,
        "recent_invoices": Invoice::query()
            .with(Invoice::store.with(Store::user))
            .latest(Invoice::created_at)
            .limit(5)
            .get()
            .await?,
    })))
}
