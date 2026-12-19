use laravel::db;
use laravel::model::{BelongsTo, HasMany, HasOne, model};
use laravel::prelude::Enum;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{Invoice, Store};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PlanStatus {
    Active,
    Archived,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IntervalUnit {
    Day,
    Week,
    Month,
    Year,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionStatus {
    Active,
    PastDue,
    Paused,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CycleStatus {
    Pending,
    Invoiced,
    Paid,
    PastDue,
}

#[model(route_key = "public_id")]
pub struct SubscriptionPlan {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub store_id: u64,
    pub public_id: String,
    pub external_id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    #[default]
    pub status: PlanStatus,
    pub amount: i64,
    pub interval_unit: IntervalUnit,
    pub interval_count: i32,
    #[default]
    pub invoice_expires_in_seconds: i32,
    pub metadata: Option<serde_json::Value>,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub store: BelongsTo<Store>,
}

impl SubscriptionPlan {
    pub fn snapshot(&self) -> PlanSnapshot {
        PlanSnapshot {
            public_id: self.public_id.clone(),
            name: self.name.clone(),
            amount: self.amount,
            interval_unit: self.interval_unit,
            interval_count: self.interval_count,
        }
    }
}

/// The plan's terms as of the subscription's latest invoice.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct PlanSnapshot {
    pub public_id: String,
    pub name: String,
    pub amount: i64,
    pub interval_unit: IntervalUnit,
    pub interval_count: i32,
}

impl PlanSnapshot {
    pub fn next(&self, from: Timestamp) -> Timestamp {
        let count = i64::from(self.interval_count);
        let span = match self.interval_unit {
            IntervalUnit::Day => count.days(),
            IntervalUnit::Week => count.weeks(),
            IntervalUnit::Month => count.months(),
            IntervalUnit::Year => count.years(),
        };

        from.plus(span)
    }
}

#[model(route_key = "public_id")]
pub struct SubscriptionCustomer {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub store_id: u64,
    pub public_id: String,
    pub external_id: Option<String>,
    pub email: Option<String>,
    pub name: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub store: BelongsTo<Store>,
}

#[model(route_key = "public_id")]
pub struct Subscription {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub store_id: u64,
    #[serde(skip)]
    pub plan_id: u64,
    #[serde(skip)]
    pub customer_id: u64,
    pub public_id: String,
    pub external_id: Option<String>,
    #[default]
    pub status: SubscriptionStatus,
    pub plan_snapshot: PlanSnapshot,
    pub starts_at: Timestamp,
    pub current_period_start: Timestamp,
    pub current_period_end: Timestamp,
    pub next_billing_at: Option<Timestamp>,
    pub paused_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub store: BelongsTo<Store>,
    #[belongs_to]
    pub plan: BelongsTo<SubscriptionPlan>,
    #[belongs_to]
    pub customer: BelongsTo<SubscriptionCustomer>,
    #[has_many]
    pub cycles: HasMany<SubscriptionCycle>,
    #[has_many]
    pub invoices: HasMany<Invoice>,
    #[has_one(latest_of_many)]
    pub latest_invoice: HasOne<Option<Invoice>>,
}

#[model(route_key = "public_id")]
pub struct SubscriptionCycle {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub subscription_id: u64,
    pub public_id: String,
    #[default]
    pub status: CycleStatus,
    pub period_start: Timestamp,
    pub period_end: Timestamp,
    pub due_at: Timestamp,
    #[default]
    pub attempts: i32,
    pub past_due_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub subscription: BelongsTo<Subscription>,
    #[has_many]
    pub invoices: HasMany<Invoice>,
}
