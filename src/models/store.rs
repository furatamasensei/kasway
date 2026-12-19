use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, HasMany, HasManyThrough, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    Invoice, InvoiceStatus, PaymentLink, Subscription, SubscriptionCustomer, SubscriptionPlan, User, WebhookDelivery,
    WebhookEndpoint, WebhookEvent,
};
use crate::support::{self, CheckoutError};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StoreStatus {
    Active,
    Disabled,
    Archived,
}

/// The paid plan of a store beyond the one included with every account.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Entitlement {
    Active,
    Grace,
    Expired,
}

/// What happens when a customer's country has no regional price.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FallbackPolicy {
    FailClosed,
    AllowDefaultPrice,
}

#[model(route_key = "public_id")]
pub struct Store {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub user_id: u64,
    pub public_id: String,
    pub name: String,
    pub slug: String,
    #[default]
    pub status: StoreStatus,
    #[default]
    pub included: bool,
    pub entitlement: Option<Entitlement>,
    #[default]
    pub fallback_policy: FallbackPolicy,
    pub sellable_countries: Json<Vec<String>>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_one]
    pub setup: HasOne<Option<StoreSetup>>,
    #[has_many]
    pub invoices: HasMany<Invoice>,
    #[has_many(filter = Invoice::status.eq(InvoiceStatus::Paid))]
    pub paid_invoices: HasMany<Invoice>,
    #[has_many]
    pub payment_links: HasMany<PaymentLink>,
    #[has_many]
    pub subscription_plans: HasMany<SubscriptionPlan>,
    #[has_many]
    pub subscription_customers: HasMany<SubscriptionCustomer>,
    #[has_many]
    pub subscriptions: HasMany<Subscription>,
    #[has_many]
    pub webhook_endpoints: HasMany<WebhookEndpoint>,
    #[has_many]
    pub webhook_events: HasMany<WebhookEvent>,
    #[has_many_through(Store::webhook_events, WebhookEvent::deliveries)]
    pub webhook_deliveries: HasManyThrough<WebhookDelivery>,
}

impl Store {
    /// The included store always takes payments; the others need an active plan.
    pub fn takes_payments(&self) -> bool {
        self.included
            || (self.status == StoreStatus::Active
                && matches!(self.entitlement, Some(Entitlement::Active | Entitlement::Grace)))
    }

    pub fn ensure_takes_payments(&self) -> Result<(), CheckoutError> {
        if self.takes_payments() {
            Ok(())
        } else {
            Err(CheckoutError::EntitlementRequired)
        }
    }
}

#[model]
pub struct StoreSetup {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub store_id: u64,
    pub main_address: Option<String>,
    #[default]
    pub tax_enabled: bool,
    pub tax_address: Option<String>,
    pub tax_percentage: Option<f64>,
    #[default]
    pub split_enabled: bool,
    pub splits: Json<Vec<Split>>,
    pub redirect_url: Option<String>,
    pub webhook_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub store: BelongsTo<Store>,
}

/// A share of every payment that goes to someone other than the merchant.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Split {
    #[validate(required, max_length(120))]
    pub identifier: String,
    #[validate(required, max_length(255))]
    pub address: String,
    #[validate(required, min_value(0.01), max_value(100))]
    pub percentage: f64,
}

pub struct StorePolicy;

#[policy]
impl StorePolicy {
    pub fn manage(user: &User, store: &Store) -> Access {
        if user.id == store.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Store)]
pub struct StoreFactory;

impl StoreFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Store> {
        create!(Store {
            user: User::factory(),
            public_id: support::public_id("store", 12),
            name: fake.company(),
            slug: support::public_id("s", 8).replace('_', "-"),
            status: StoreStatus::Active,
            included: true,
            sellable_countries: Vec::<String>::new(),
        })
    }
}

#[factory(StoreSetup)]
pub struct StoreSetupFactory;

impl StoreSetupFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<StoreSetup> {
        create!(StoreSetup {
            store: Store::factory(),
            splits: Vec::<Split>::new()
        })
    }
}
