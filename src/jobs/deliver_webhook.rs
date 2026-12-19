use hmac::{Hmac, KeyInit, Mac};
use laravel::http::client::{Client, reqwest};
use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use serde_json::json;
use sha2::Sha256;

use crate::models::{DeliveryStatus, WebhookDelivery};
use crate::support::webhook_url;

const KEPT_RESPONSE_CHARACTERS: usize = 4096;

/// Send one webhook. Receivers check `X-Kasway-Signature` against the timestamp and raw body.
#[derive(Queueable)]
pub struct DeliverWebhook {
    pub delivery_id: u64,
}

#[job(tries = 5, backoff = [1.minutes(), 2.minutes(), 4.minutes(), 8.minutes()])]
impl DeliverWebhook {
    async fn handle(self) -> laravel::Result<()> {
        let mut delivery = WebhookDelivery::query()
            .with(WebhookDelivery::webhook_event)
            .with(WebhookDelivery::webhook_endpoint)
            .find_or_fail(self.delivery_id)
            .await?;

        update!(delivery { attempts += 1, last_attempted_at: laravel::now() }).await?;

        let (status, body) = match send(&delivery).await {
            Ok(answer) => answer,
            Err(error) => {
                update!(delivery {
                    error: error.to_string()
                })
                .await?;

                return Err(error);
            }
        };

        update!(delivery {
            response_status: i32::from(status),
            response_body: body,
            error: None
        })
        .await?;

        if !(200..300).contains(&status) {
            return Err(laravel::Error::msg(format!("the webhook endpoint answered {status}")));
        }

        update!(delivery {
            status: DeliveryStatus::Succeeded,
            delivered_at: laravel::now()
        })
        .await?;

        Ok(())
    }

    async fn failed(self, _error: &laravel::Error) -> laravel::Result<()> {
        update!(WebhookDelivery::query().filter(WebhookDelivery::id.eq(self.delivery_id)) {
            status: DeliveryStatus::Failed,
        })
        .await?;

        Ok(())
    }
}

async fn send(delivery: &WebhookDelivery) -> laravel::Result<(u16, String)> {
    let endpoint = &delivery.webhook_endpoint;
    let event = &delivery.webhook_event;

    // Resolve again and connect only there: DNS may have changed since the URL was saved.
    let target = webhook_url::resolve(&endpoint.url).await.map_err(laravel::Error::msg)?;

    if target.addresses.is_empty() {
        return Err(laravel::Error::msg("the webhook host can't be resolved"));
    }

    let body = json!({
        "id": event.id,
        "type": event.event_type,
        "resource_type": event.resource_type,
        "resource_id": event.resource_id,
        "created_at": event.created_at,
        "data": event.payload,
    })
    .to_string();
    let timestamp = laravel::now().timestamp().as_second().to_string();

    let response = Client::new()
        .configure_transport(move |transport| {
            transport
                .redirect(reqwest::redirect::Policy::none())
                .resolve_to_addrs(&target.host, &target.addresses)
        })
        .post(&endpoint.url)
        .timeout(10.seconds())
        .header("user-agent", "Kasway-Webhooks/1.0")
        .header("x-kasway-event", json!(event.event_type).as_str().unwrap_or_default())
        .header("x-kasway-delivery", delivery.id.to_string())
        .header("x-kasway-timestamp", &timestamp)
        .header("x-kasway-webhook-version", "1")
        .header("x-kasway-signature", signature(&endpoint.secret, &timestamp, &body))
        .body(body, "application/json")
        .await?;

    Ok((
        response.status().as_u16(),
        response.text().chars().take(KEPT_RESPONSE_CHARACTERS).collect(),
    ))
}

pub fn signature(secret: &str, timestamp: &str, body: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any length");
    mac.update(format!("{timestamp}.{body}").as_bytes());

    format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
}
