use laravel::http::Created;
use laravel::model::update;

use super::{WithSecret, new_secret};
use crate::models::WebhookEndpoint;

/// Replace the signing secret. Deliveries use the new one right away.
pub async fn store(mut webhook_endpoint: WebhookEndpoint) -> laravel::Result<Created<WithSecret>> {
    let secret = new_secret();
    update!(webhook_endpoint {
        secret: &secret,
        secret_rotated_at: laravel::now()
    })
    .await?;

    Ok(Created(WithSecret {
        endpoint: webhook_endpoint,
        secret,
    }))
}
