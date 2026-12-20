use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, Sometimes};
use serde_json::{Value, json};

use crate::http::guards::TokenScope;
use crate::models::{Store, StoreStatus, User};
use crate::support;

pub mod invoices;
pub mod overview;
pub mod payment_links;
pub mod regional_pricing;
pub mod setup;
pub mod subscription_customers;
pub mod subscription_plans;
pub mod subscriptions;
pub mod webhook_deliveries;
pub mod webhook_endpoints;
pub mod webhook_events;

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
pub struct NewStore {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, max_length(80), regex(r"\A[a-z0-9][a-z0-9-]*\z"))]
    slug: String,
    metadata: Option<Value>,
}

#[laravel::input(fills = Store)]
#[validate(authenticated, rules = Self::rules)]
pub struct EditStore {
    #[validate(required, max_length(120))]
    name: Sometimes<String>,
    #[validate(required, max_length(80), regex(r"\A[a-z0-9][a-z0-9-]*\z"))]
    slug: Sometimes<String>,
    #[validate(one_of([StoreStatus::Active, StoreStatus::Disabled, StoreStatus::Archived]))]
    status: Sometimes<StoreStatus>,
    metadata: Sometimes<Option<Value>>,
}

impl NewStore {
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user = request.user::<User>().await?.or_abort(401)?;

        Ok(rules.field("slug", [Rule::unique(Store::slug).filter(Store::user_id.eq(user.id))]))
    }
}

impl EditStore {
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let store: Store = request.bound().await?;
        let others = Rule::unique(Store::slug)
            .filter(Store::user_id.eq(store.user_id))
            .ignore(store.id);

        Ok(rules.field("slug", [others]))
    }
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<Vec<Store>>> {
    let mut query = user.stores().order_by(Store::id);
    if let Some(bound_store_id) = request.extension::<TokenScope>().and_then(|scope| scope.store_id) {
        query = query.filter(Store::id.eq(bound_store_id));
    }

    Ok(Json(query.get().await?))
}

/// Add a store. It can't take payments until Kasway activates a plan for it.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewStore>,
) -> laravel::Result<Created<Store>> {
    let store = create!(Store {
        user: &user,
        public_id: support::public_id("store", 12),
        name: input.name,
        slug: input.slug,
        sellable_countries: Vec::<String>::new(),
        metadata: input.metadata,
    })
    .await?;

    Ok(Created(store))
}

pub async fn show(store: Store) -> laravel::Result<Json<Value>> {
    let mut body = serde_json::to_value(&store)?;
    body["takes_payments"] = json!(store.takes_payments());

    Ok(Json(body))
}

pub async fn update(mut store: Store, Valid(input): Valid<EditStore>) -> laravel::Result<Json<Store>> {
    update!(store { ..input }).await?;

    Ok(Json(store))
}
