use laravel::crypt::Encrypted;
use laravel::db::Json;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Store;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum WebhookEventType {
    #[serde(rename = "invoice.created")]
    InvoiceCreated,
    #[serde(rename = "invoice.cancelled")]
    InvoiceCancelled,
    #[serde(rename = "invoice.expired")]
    InvoiceExpired,
    #[serde(rename = "payment.confirmed")]
    PaymentConfirmed,
    #[serde(rename = "invoice.paid")]
    InvoicePaid,
    #[serde(rename = "invoice.refunded")]
    InvoiceRefunded,
    #[serde(rename = "subscription.created")]
    SubscriptionCreated,
    #[serde(rename = "subscription.paused")]
    SubscriptionPaused,
    #[serde(rename = "subscription.resumed")]
    SubscriptionResumed,
    #[serde(rename = "subscription.cancelled")]
    SubscriptionCancelled,
    #[serde(rename = "subscription.invoice.created")]
    SubscriptionInvoiceCreated,
    #[serde(rename = "subscription.invoice.paid")]
    SubscriptionInvoicePaid,
    #[serde(rename = "subscription.price.changed")]
    SubscriptionPriceChanged,
    #[serde(rename = "subscription.past_due")]
    SubscriptionPastDue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryStatus {
    Pending,
    Succeeded,
    Failed,
}

#[model]
pub struct WebhookEndpoint {
    pub id: u64,
    #[serde(skip)]
    pub store_id: u64,
    pub url: String,
    pub events: Json<Vec<WebhookEventType>>,
    #[serde(skip)]
    pub secret: Encrypted<String>,
    pub paused_at: Option<Timestamp>,
    pub secret_rotated_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub store: BelongsTo<Store>,
    #[has_many]
    pub deliveries: HasMany<WebhookDelivery>,
}

#[model]
pub struct WebhookEvent {
    pub id: u64,
    #[serde(skip)]
    pub store_id: u64,
    pub event_type: WebhookEventType,
    pub resource_type: String,
    pub resource_id: String,
    pub payload: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub store: BelongsTo<Store>,
    #[has_many]
    pub deliveries: HasMany<WebhookDelivery>,
}

#[model]
pub struct WebhookDelivery {
    pub id: u64,
    pub webhook_event_id: u64,
    pub webhook_endpoint_id: u64,
    #[default]
    pub status: DeliveryStatus,
    #[default]
    pub attempts: i32,
    pub response_status: Option<i32>,
    pub response_body: Option<String>,
    pub error: Option<String>,
    #[default]
    pub is_replay: bool,
    pub last_attempted_at: Option<Timestamp>,
    pub delivered_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub webhook_event: BelongsTo<WebhookEvent>,
    #[belongs_to]
    pub webhook_endpoint: BelongsTo<WebhookEndpoint>,
}
