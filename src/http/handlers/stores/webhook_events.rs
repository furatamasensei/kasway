use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::models::{Store, WebhookEvent, WebhookEventType};

pub mod replays;

#[laravel::query]
pub struct Filters {
    event_type: Option<WebhookEventType>,
    #[default = 20]
    #[validate(between(1, 100))]
    per_page: u64,
}

pub async fn index(store: Store, Query(filters): Query<Filters>) -> laravel::Result<Json<Paginator<WebhookEvent>>> {
    let events = store
        .webhook_events()
        .filter(WebhookEvent::event_type.eq_if_some(filters.event_type))
        .order_by(WebhookEvent::id.desc())
        .paginate(filters.per_page)
        .await?
        .with_query_string();

    Ok(Json(events))
}

pub async fn show(mut webhook_event: WebhookEvent) -> laravel::Result<Json<WebhookEvent>> {
    webhook_event.load(WebhookEvent::deliveries).await?;

    Ok(Json(webhook_event))
}
