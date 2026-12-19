use laravel::http::Created;
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::Value;

use crate::models::{Store, SubscriptionCustomer};
use crate::support;

#[laravel::query]
pub struct Filters {
    #[validate(max_length(100))]
    search: Option<String>,
    #[default = 20]
    #[validate(between(1, 100))]
    per_page: u64,
}

#[laravel::input(fills = SubscriptionCustomer)]
#[validate(authenticated)]
pub struct NewCustomer {
    #[validate(
        max_length(255),
        unique(
            SubscriptionCustomer::external_id,
            filter = SubscriptionCustomer::store_id.eq(route::<Store>("store"))
        )
    )]
    pub external_id: Option<String>,
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    #[validate(max_length(255))]
    pub name: Option<String>,
    pub metadata: Option<Value>,
}

#[laravel::input(fills = SubscriptionCustomer)]
#[validate(authenticated)]
pub struct EditCustomer {
    #[validate(
        max_length(255),
        unique(
            SubscriptionCustomer::external_id,
            ignore = route("subscription_customer"),
            filter = SubscriptionCustomer::store_id.eq(route::<Store>("store"))
        )
    )]
    external_id: Sometimes<Option<String>>,
    #[validate(email, max_length(255))]
    email: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    name: Sometimes<Option<String>>,
    metadata: Sometimes<Option<Value>>,
}

pub async fn index(
    store: Store,
    Query(filters): Query<Filters>,
) -> laravel::Result<Json<Paginator<SubscriptionCustomer>>> {
    let customers = store
        .subscription_customers()
        .when_some(filters.search, |query, search| {
            query.filter(
                SubscriptionCustomer::name.contains(&search)
                    | SubscriptionCustomer::email.contains(&search)
                    | SubscriptionCustomer::public_id.contains(&search),
            )
        })
        .order_by(SubscriptionCustomer::id.desc())
        .paginate(filters.per_page)
        .await?
        .with_query_string();

    Ok(Json(customers))
}

pub async fn store(store: Store, Valid(input): Valid<NewCustomer>) -> laravel::Result<Created<SubscriptionCustomer>> {
    Ok(Created(add(&store, input).await?))
}

pub async fn add(store: &Store, input: NewCustomer) -> laravel::Result<SubscriptionCustomer> {
    create!(SubscriptionCustomer {
        store,
        public_id: support::public_id("cus", 16),
        ..input
    })
    .await
}

pub async fn show(subscription_customer: SubscriptionCustomer) -> Json<SubscriptionCustomer> {
    Json(subscription_customer)
}

pub async fn update(
    mut subscription_customer: SubscriptionCustomer,
    Valid(input): Valid<EditCustomer>,
) -> laravel::Result<Json<SubscriptionCustomer>> {
    update!(subscription_customer { ..input }).await?;

    Ok(Json(subscription_customer))
}
