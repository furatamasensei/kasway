use laravel::model::{BelongsTo, HasMany, HasOne, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{PaymentIntent, PaymentLink, Store, Subscription, SubscriptionCycle};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceStatus {
    Open,
    Paid,
    Cancelled,
    Expired,
    Refunded,
}

/// Who covers Kasway's service fee.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FeeDelegation {
    MerchantSubsidized,
    CustomerPays,
}

/// Whether funds pass through a refund-window escrow covenant or split directly on payment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SettlementMode {
    #[default]
    Escrow,
    Direct,
}

#[model(route_key = "public_id")]
pub struct Invoice {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub store_id: u64,
    #[serde(skip)]
    pub payment_link_id: Option<u64>,
    #[serde(skip)]
    pub subscription_id: Option<u64>,
    #[serde(skip)]
    pub subscription_cycle_id: Option<u64>,
    pub public_id: String,
    pub external_id: Option<String>,
    #[default]
    pub status: InvoiceStatus,
    pub network: String,
    pub asset: String,
    pub payment_address: Option<String>,
    pub payment_reference: String,
    pub fee_delegation: FeeDelegation,
    #[default]
    pub settlement_mode: SettlementMode,
    pub subtotal_amount: i64,
    pub service_fee_amount: i64,
    pub total_amount: i64,
    pub country_code: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub expires_at: Timestamp,
    pub paid_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub store: BelongsTo<Store>,
    #[belongs_to]
    pub payment_link: BelongsTo<Option<PaymentLink>>,
    #[belongs_to]
    pub subscription: BelongsTo<Option<Subscription>>,
    #[belongs_to]
    pub subscription_cycle: BelongsTo<Option<SubscriptionCycle>>,
    #[has_many]
    pub items: HasMany<InvoiceItem>,
    #[has_one]
    pub payment_intent: HasOne<Option<PaymentIntent>>,
}

#[model]
pub struct InvoiceItem {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub invoice_id: u64,
    pub name: String,
    pub quantity: i32,
    pub unit_amount: i64,
    pub total_amount: i64,
    pub image_url: Option<String>,

    #[belongs_to]
    pub invoice: BelongsTo<Invoice>,
}
