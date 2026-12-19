use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Invoice, InvoiceStatus, LinkStatus, PaymentLink, Store, StoreSetup};

/// Everything the merchant dashboard's home page shows.
pub async fn show(store: Store) -> laravel::Result<Json<Value>> {
    let month_ago = laravel::now().minus(30.days());
    let setup = StoreSetup::first_where(StoreSetup::store_id.eq(store.id)).await?;

    Ok(Json(json!({
        "store": store,
        "setup_ready": setup.is_some_and(|setup| setup.main_address.is_some()),
        "open_invoices": store.invoices().filter(Invoice::status.eq(InvoiceStatus::Open)).count().await?,
        "paid_volume_30d": store
            .paid_invoices()
            .filter(Invoice::paid_at.ge(month_ago))
            .sum::<i64>(Invoice::total_amount)
            .await?
            .unwrap_or(0),
        "active_payment_links": store
            .payment_links()
            .filter(PaymentLink::status.eq(LinkStatus::Active))
            .count()
            .await?,
        "recent_invoices": store.invoices().latest(Invoice::created_at).limit(5).get().await?,
    })))
}
