use laravel::config::Section;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};
use serde::Serialize;

use crate::config::kasway::Payments;
use crate::models::{Split, Store, StoreSetup, User};
use crate::rules::{KaspaAddress, TwoDecimals};
use crate::support::fees::Rates;

pub mod import;

#[laravel::input(fills = StoreSetup)]
#[validate(authenticated)]
pub struct EditSetup {
    #[validate(required, KaspaAddress)]
    main_address: Sometimes<String>,
    tax_enabled: Sometimes<bool>,
    #[validate(KaspaAddress)]
    tax_address: Sometimes<Option<String>>,
    #[validate(min_value(0), max_value(100), TwoDecimals)]
    tax_percentage: Sometimes<Option<f64>>,
    split_enabled: Sometimes<bool>,
    #[validate(max_items(5))]
    splits: Sometimes<Vec<Split>>,
    #[validate(url("https"), max_length(255))]
    redirect_url: Sometimes<Option<String>>,
    #[validate(url("https"), max_length(255))]
    webhook_url: Sometimes<Option<String>>,
}

/// A store's payout settings and the hash of its rates, once they're complete.
#[derive(Serialize)]
pub struct SetupDetails {
    #[serde(flatten)]
    setup: StoreSetup,
    config_commitment: Option<String>,
}

impl SetupDetails {
    fn new(setup: StoreSetup, payments: &Payments) -> Self {
        let config_commitment = Rates::resolve(Some(&setup), payments)
            .ok()
            .map(|rates| rates.commitment());

        Self {
            setup,
            config_commitment,
        }
    }
}

pub async fn show(store: Store, payments: Section<Payments>) -> laravel::Result<Json<SetupDetails>> {
    let setup = StoreSetup::query()
        .filter(StoreSetup::store_id.eq(store.id))
        .first_or_fail()
        .await?;

    Ok(Json(SetupDetails::new(setup, &payments)))
}

pub async fn update(
    store: Store,
    Authenticated(user): Authenticated<User>,
    payments: Section<Payments>,
    Valid(input): Valid<EditSetup>,
) -> laravel::Result<Json<SetupDetails>> {
    let setup = db::transaction(async |_| {
        let mut setup = find_or_create(&store).await?;
        update!(setup { ..input }).await?;
        finish(&setup, user, &payments).await?;

        Ok(setup)
    })
    .await?;

    Ok(Json(SetupDetails::new(setup, &payments)))
}

async fn find_or_create(store: &Store) -> laravel::Result<StoreSetup> {
    StoreSetup::first_or_create(
        StoreSetup::store_id.eq(store.id),
        create!(StoreSetup {
            store,
            splits: Vec::<Split>::new(),
            ..
        }),
    )
    .await
}

/// Refuse rates that no invoice could use, then mark the merchant as onboarded.
async fn finish(setup: &StoreSetup, mut user: User, payments: &Payments) -> laravel::Result<()> {
    if setup.main_address.is_none() {
        invalid!(main_address => "The main address field is required.");
    }

    Rates::resolve(Some(setup), payments)?;

    if !user.onboarded {
        update!(user { onboarded: true }).await?;
    }

    Ok(())
}
