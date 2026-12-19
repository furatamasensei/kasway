use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde::Serialize;

use crate::models::{Store, WebhookDelivery, WebhookEndpoint, WebhookEventType};
use crate::rules::WebhookUrl;

pub mod secret;
pub mod test_events;

#[laravel::input]
#[validate(authenticated)]
pub struct NewEndpoint {
    #[validate(bail, required, max_length(2048), WebhookUrl)]
    url: String,
    #[validate(required, distinct)]
    events: Vec<WebhookEventType>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditEndpoint {
    #[validate(bail, required, max_length(2048), WebhookUrl)]
    url: Sometimes<String>,
    #[validate(required, distinct)]
    events: Sometimes<Vec<WebhookEventType>>,
    /// Whether deliveries stop until it's turned off again.
    paused: Option<bool>,
}

/// An endpoint with its signing secret, which is only shown when it's created or replaced.
#[derive(Serialize)]
pub struct WithSecret {
    #[serde(flatten)]
    endpoint: WebhookEndpoint,
    secret: String,
}

fn new_secret() -> String {
    format!("whsec_{}", laravel::str::random(48))
}

pub async fn index(store: Store) -> laravel::Result<Json<Vec<WebhookEndpoint>>> {
    Ok(Json(
        store
            .webhook_endpoints()
            .order_by(WebhookEndpoint::id.desc())
            .get()
            .await?,
    ))
}

pub async fn store(store: Store, Valid(input): Valid<NewEndpoint>) -> laravel::Result<Created<WithSecret>> {
    let secret = new_secret();
    let endpoint = create!(WebhookEndpoint {
        store: &store,
        url: input.url,
        events: input.events,
        secret: &secret
    })
    .await?;

    Ok(Created(WithSecret { endpoint, secret }))
}

pub async fn show(webhook_endpoint: WebhookEndpoint) -> laravel::Result<Json<WebhookEndpoint>> {
    let endpoint = WebhookEndpoint::query()
        .with(WebhookEndpoint::deliveries.query(|deliveries| deliveries.order_by(WebhookDelivery::id.desc()).limit(20)))
        .find_or_fail(webhook_endpoint.id)
        .await?;

    Ok(Json(endpoint))
}

pub async fn update(
    mut webhook_endpoint: WebhookEndpoint,
    Valid(input): Valid<EditEndpoint>,
) -> laravel::Result<Json<WebhookEndpoint>> {
    if let Some(url) = input.url.present() {
        update!(webhook_endpoint { url }).await?;
    }

    if let Some(events) = input.events.present() {
        update!(webhook_endpoint { events }).await?;
    }

    if let Some(paused) = input.paused {
        update!(webhook_endpoint {
            paused_at: paused.then(|| laravel::now().timestamp())
        })
        .await?;
    }

    Ok(Json(webhook_endpoint))
}

pub async fn destroy(webhook_endpoint: WebhookEndpoint) -> laravel::Result<NoContent> {
    webhook_endpoint.delete().await?;

    Ok(NoContent)
}
