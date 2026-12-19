use laravel::prelude::*;

use crate::actions::webhooks;
use crate::models::WebhookDelivery;

/// Send the same event to the same endpoint again.
pub async fn store(mut webhook_delivery: WebhookDelivery) -> laravel::Result<(StatusCode, Json<WebhookDelivery>)> {
    webhook_delivery
        .load((WebhookDelivery::webhook_event, WebhookDelivery::webhook_endpoint))
        .await?;

    let replay = webhooks::deliver(
        &webhook_delivery.webhook_event,
        &webhook_delivery.webhook_endpoint,
        true,
    )
    .await?;

    Ok((StatusCode::ACCEPTED, Json(replay)))
}
