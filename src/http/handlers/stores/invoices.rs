use laravel::db::col;
use laravel::http::{Created, NoContent};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::actions::invoices::{self, NewInvoice, NewItem, PaymentSummary};
use crate::models::{FeeDelegation, Invoice, InvoiceItem, InvoiceStatus, PaymentIntent, SettlementMode, Store};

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
    status: Option<InvoiceStatus>,
    /// Only invoices that came from a payment link.
    from_payment_link: Option<bool>,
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
pub struct StoreInvoice {
    #[validate(
        max_length(255),
        unique(Invoice::external_id, filter = Invoice::store_id.eq(route::<Store>("store")))
    )]
    external_id: Option<String>,
    #[validate(required, max_items(100))]
    items: Vec<NewItem>,
    fee_delegation: Option<FeeDelegation>,
    settlement_mode: Option<SettlementMode>,
    #[transform(uppercase)]
    #[validate(min_length(2), max_length(2))]
    country_code: Option<String>,
    metadata: Option<Value>,
    expires_at: Option<Timestamp>,
}

#[derive(Serialize)]
pub struct InvoiceDetails {
    #[serde(flatten)]
    invoice: Invoice,
    payment: PaymentSummary,
}

pub async fn index(store: Store, Query(filters): Query<Filters>) -> laravel::Result<Json<Paginator<Invoice>>> {
    let column = match filters.sort {
        Some(Sort::Amount) => col("total_amount"),
        Some(Sort::Status) => col("status"),
        Some(Sort::CreatedAt) | None => col("created_at"),
    };

    let invoices = store
        .invoices()
        .with(Invoice::items)
        .filter(Invoice::status.eq_if_some(filters.status))
        .when(filters.from_payment_link == Some(true), |query| {
            query.filter(Invoice::payment_link_id.is_not_null())
        })
        .when_some(filters.search.clone(), |query, search| {
            query.filter(
                Invoice::public_id.contains(&search)
                    | Invoice::external_id.contains(&search)
                    | Invoice::items.exists_where(InvoiceItem::name.contains(&search)),
            )
        })
        .order_by(if filters.ascending { column.asc() } else { column.desc() })
        .order_by(Invoice::id.desc())
        .paginate(filters.per_page)
        .await?
        .appends(&filters);

    Ok(Json(invoices))
}

pub async fn store(store: Store, Valid(input): Valid<StoreInvoice>) -> laravel::Result<Created<Invoice>> {
    let soonest = laravel::now().plus(1.minutes()).timestamp();

    if input.expires_at.is_some_and(|at| at < soonest) {
        invalid!(expires_at => "The invoice must stay open for at least a minute.");
    }

    let invoice = invoices::create(
        &store,
        NewInvoice {
            external_id: input.external_id,
            items: input.items,
            fee_delegation: input.fee_delegation.unwrap_or(FeeDelegation::MerchantSubsidized),
            settlement_mode: input.settlement_mode.unwrap_or(SettlementMode::Escrow),
            country_code: input.country_code,
            metadata: input.metadata,
            expires_at: input.expires_at,
            payment_link_id: None,
            subscription_cycle: None,
        },
    )
    .await?;

    Ok(Created(invoice))
}

pub async fn show(store: Store, invoice: Invoice) -> laravel::Result<Json<InvoiceDetails>> {
    invoices::expire_if_due(invoice.id).await?;

    let user = store.user().first_or_fail().await?;
    let invoice = Invoice::query()
        .with(Invoice::items)
        .with(Invoice::payment_intent.with(PaymentIntent::latest_observation))
        .find_or_fail(invoice.id)
        .await?;
    let payment = invoices::summarize(&invoice, &user.effective_confirmation_policy());

    Ok(Json(InvoiceDetails { invoice, payment }))
}

/// Cancel an invoice nobody paid yet.
pub async fn destroy(invoice: Invoice) -> laravel::Result<NoContent> {
    invoices::cancel(invoice.id).await?;

    Ok(NoContent)
}
