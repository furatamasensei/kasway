use laravel::auth::social::Provider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, Faker, HasMany, HasManyThrough, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::config::kasway::Access;
use crate::models::{AccessToken, Invoice, Store};

/// The fewest confirmations any merchant can settle for.
const MINIMUM_CONFIRMATIONS: i64 = 10;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[serde(skip)]
    pub provider: Option<Provider>,
    #[serde(skip)]
    pub provider_id: Option<String>,
    pub avatar_url: Option<String>,
    #[default]
    pub onboarded: bool,
    #[serde(skip)]
    pub confirmation_policy: Option<ConfirmationPolicy>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    pub default_store_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub default_store: BelongsTo<Option<Store>>,
    #[has_many]
    pub tokens: HasMany<AccessToken>,
    #[has_many]
    pub stores: HasMany<Store>,
    #[has_many_through(User::stores, Store::invoices)]
    pub invoices: HasManyThrough<Invoice>,
    #[has_many_through(User::stores, Store::paid_invoices)]
    pub paid_invoices: HasManyThrough<Invoice>,
}

impl User {
    pub fn is_admin(&self) -> bool {
        laravel::config()
            .section::<Access>()
            .admin_emails
            .iter()
            .any(|email| email.eq_ignore_ascii_case(&self.email))
    }

    pub fn effective_confirmation_policy(&self) -> ConfirmationPolicy {
        self.confirmation_policy.clone().unwrap_or_default()
    }
}

/// How many confirmations a merchant waits for before a payment counts as final.
#[laravel::input]
#[validate(authenticated)]
#[derive(Clone, Debug, PartialEq, Serialize, db::Json)]
pub struct ConfirmationPolicy {
    #[validate(required, min_value(10), max_value(100_000))]
    pub default_confirmations: i64,
    #[serde(default)]
    #[validate(max_items(50))]
    pub overrides: Vec<ConfirmationOverride>,
}

/// Invoices of at least `minimum_amount` sompi wait for more confirmations.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ConfirmationOverride {
    #[validate(required, min_value(0))]
    pub minimum_amount: i64,
    #[validate(required, min_value(10), max_value(100_000))]
    pub confirmations: i64,
}

impl Default for ConfirmationPolicy {
    fn default() -> Self {
        Self {
            default_confirmations: MINIMUM_CONFIRMATIONS,
            overrides: Vec::new(),
        }
    }
}

impl ConfirmationPolicy {
    pub fn required_for(&self, amount: i64) -> i64 {
        self.overrides
            .iter()
            .filter(|rule| amount >= rule.minimum_amount)
            .map(|rule| rule.confirmations)
            .fold(self.default_confirmations, i64::max)
            .max(MINIMUM_CONFIRMATIONS)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }
}
