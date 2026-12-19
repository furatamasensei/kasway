use laravel::model::create;
use serde::Serialize;
use serde_json::Value;

use crate::jobs::DeliverWebhook;
use crate::models::{Invoice, WebhookDelivery, WebhookEndpoint, WebhookEvent, WebhookEventType};

/// Record an event and deliver it to every endpoint of the store that subscribes to it.
pub async fn emit(
    store_id: u64,
    event_type: WebhookEventType,
    resource_type: &str,
    resource_id: &str,
    payload: impl Serialize,
) -> laravel::Result<WebhookEvent> {
    let event = create!(WebhookEvent {
        store_id,
        event_type,
        resource_type,
        resource_id,
        payload: serde_json::to_value(payload)?,
    })
    .await?;

    fan_out(&event, false).await?;

    Ok(event)
}

pub async fn emit_invoice(event_type: WebhookEventType, invoice_id: u64, extra: Value) -> laravel::Result<()> {
    let invoice = Invoice::query()
        .with(Invoice::items)
        .with(Invoice::payment_intent)
        .find_or_fail(invoice_id)
        .await?;
    let mut payload = serde_json::to_value(&invoice)?;

    if let (Some(payload), Value::Object(extra)) = (payload.as_object_mut(), extra) {
        payload.extend(extra);
    }

    emit(invoice.store_id, event_type, "invoice", &invoice.public_id, payload).await?;

    Ok(())
}

pub async fn fan_out(event: &WebhookEvent, is_replay: bool) -> laravel::Result<Vec<WebhookDelivery>> {
    let endpoints = WebhookEndpoint::query()
        .filter(WebhookEndpoint::store_id.eq(event.store_id))
        .filter(WebhookEndpoint::paused_at.is_null())
        .get()
        .await?;
    let mut deliveries = Vec::new();

    for endpoint in endpoints
        .iter()
        .filter(|endpoint| endpoint.events.contains(&event.event_type))
    {
        deliveries.push(deliver(event, endpoint, is_replay).await?);
    }

    Ok(deliveries)
}

pub async fn deliver(
    event: &WebhookEvent,
    endpoint: &WebhookEndpoint,
    is_replay: bool,
) -> laravel::Result<WebhookDelivery> {
    let delivery = create!(WebhookDelivery {
        webhook_event: event,
        webhook_endpoint: endpoint,
        is_replay
    })
    .await?;

    DeliverWebhook {
        delivery_id: delivery.id,
    }
    .dispatch()
    .await?;

    Ok(delivery)
}
