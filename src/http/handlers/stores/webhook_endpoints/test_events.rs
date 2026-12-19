use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::webhooks;
use crate::models::{WebhookDelivery, WebhookEndpoint, WebhookEvent, WebhookEventType};

#[laravel::input]
#[validate(authenticated)]
pub struct TestEvent {
    #[validate(required)]
    event_type: WebhookEventType,
    payload: Option<Value>,
}

/// Send a test event to one endpoint, so a merchant can try their integration.
pub async fn store(
    webhook_endpoint: WebhookEndpoint,
    Valid(input): Valid<TestEvent>,
) -> laravel::Result<(StatusCode, Json<WebhookDelivery>)> {
    if webhook_endpoint.paused_at.is_some() || !webhook_endpoint.events.contains(&input.event_type) {
        laravel::abort!(422, "The endpoint is paused or doesn't listen for that event.");
    }

    let default = json!({ "test": true, "webhook_endpoint_id": webhook_endpoint.id });
    let event = create!(WebhookEvent {
        store_id: webhook_endpoint.store_id,
        event_type: input.event_type,
        resource_type: "test",
        resource_id: webhook_endpoint.id.to_string(),
        payload: input.payload.unwrap_or(default),
    })
    .await?;

    Ok((
        StatusCode::ACCEPTED,
        Json(webhooks::deliver(&event, &webhook_endpoint, false).await?),
    ))
}
