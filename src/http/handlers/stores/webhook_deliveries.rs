use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::models::{DeliveryStatus, Store, WebhookDelivery, WebhookEvent, WebhookEventType};

pub mod replays;

#[laravel::query]
pub struct Filters {
    webhook_event_id: Option<u64>,
    webhook_endpoint_id: Option<u64>,
    status: Option<DeliveryStatus>,
    is_replay: Option<bool>,
    event_type: Option<WebhookEventType>,
    #[default = 20]
    #[validate(between(1, 100))]
    per_page: u64,
}

pub async fn index(store: Store, Query(filters): Query<Filters>) -> laravel::Result<Json<Paginator<WebhookDelivery>>> {
    let deliveries = store
        .webhook_deliveries()
        .with(WebhookDelivery::webhook_event)
        .filter(WebhookDelivery::webhook_event_id.eq_if_some(filters.webhook_event_id))
        .filter(WebhookDelivery::webhook_endpoint_id.eq_if_some(filters.webhook_endpoint_id))
        .filter(WebhookDelivery::status.eq_if_some(filters.status))
        .filter(WebhookDelivery::is_replay.eq_if_some(filters.is_replay))
        .when_some(filters.event_type, |query, event_type| {
            query.has_where(WebhookDelivery::webhook_event, WebhookEvent::event_type.eq(event_type))
        })
        .order_by(WebhookDelivery::id.desc())
        .paginate(filters.per_page)
        .await?
        .with_query_string();

    Ok(Json(deliveries))
}

pub async fn show(mut webhook_delivery: WebhookDelivery) -> laravel::Result<Json<WebhookDelivery>> {
    webhook_delivery
        .load((WebhookDelivery::webhook_event, WebhookDelivery::webhook_endpoint))
        .await?;

    Ok(Json(webhook_delivery))
}
