use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{FeeDelegation, Invoice, Store};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum LinkStatus {
    Active,
    Disabled,
}

/// A reusable checkout: every visitor who pays gets a fresh invoice.
#[model(route_key = "public_id")]
pub struct PaymentLink {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub store_id: u64,
    pub public_id: String,
    #[default]
    pub status: LinkStatus,
    pub title: String,
    pub amount: i64,
    #[default]
    pub fee_delegation: FeeDelegation,
    pub country_code: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub store: BelongsTo<Store>,
    #[has_many]
    pub invoices: HasMany<Invoice>,
}
