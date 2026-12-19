use laravel::prelude::*;

use crate::actions::webhooks;
use crate::models::{WebhookDelivery, WebhookEvent};

/// Send an event again to every endpoint that listens for it now.
pub async fn store(webhook_event: WebhookEvent) -> laravel::Result<(StatusCode, Json<Vec<WebhookDelivery>>)> {
    Ok((
        StatusCode::ACCEPTED,
        Json(webhooks::fan_out(&webhook_event, true).await?),
    ))
}
