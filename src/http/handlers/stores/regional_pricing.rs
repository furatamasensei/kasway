use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::models::{FallbackPolicy, Store};
use crate::support::countries;

/// Where a store sells, and what happens everywhere else.
#[laravel::input]
#[validate(authenticated)]
pub struct Pricing {
    #[validate(required)]
    fallback_policy: FallbackPolicy,
    #[transform(uppercase)]
    #[validate(max_items(250), distinct)]
    sellable_countries: Vec<String>,
}

pub async fn show(store: Store) -> Json<Value> {
    settings(&store)
}

pub async fn update(mut store: Store, Valid(input): Valid<Pricing>) -> laravel::Result<Json<Value>> {
    let supported = |code: &String| countries::SUPPORTED.iter().any(|country| country.code == code);

    if !input.sellable_countries.iter().all(supported) {
        invalid!(sellable_countries => "Kasway doesn't support one of these countries.");
    }

    update!(store {
        fallback_policy: input.fallback_policy,
        sellable_countries: input.sellable_countries
    })
    .await?;

    Ok(settings(&store))
}

fn settings(store: &Store) -> Json<Value> {
    Json(json!({
        "fallback_policy": store.fallback_policy,
        "sellable_countries": store.sellable_countries,
    }))
}
