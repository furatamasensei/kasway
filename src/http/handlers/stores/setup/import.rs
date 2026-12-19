use laravel::config::Section;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::{SetupDetails, find_or_create, finish};
use crate::config::kasway::Payments;
use crate::models::{Store, StorePolicy, StoreSetup, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    Payout,
    Tax,
    Split,
    Redirects,
    Webhook,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Import {
    /// The store to copy from.
    #[validate(required)]
    from: String,
    /// What to copy. Leave it out to copy everything.
    sections: Option<Vec<Part>>,
}

/// Copy settings from another store of the same merchant.
pub async fn store(
    store: Store,
    Authenticated(user): Authenticated<User>,
    payments: Section<Payments>,
    Valid(input): Valid<Import>,
) -> laravel::Result<Json<SetupDetails>> {
    let source = Store::query()
        .filter(Store::public_id.eq(input.from))
        .first_or_fail()
        .await?;
    user.authorize(StorePolicy::manage, &source).await?;

    let source = StoreSetup::query()
        .filter(StoreSetup::store_id.eq(source.id))
        .first_or_fail()
        .await?;
    let wants = |section| {
        input
            .sections
            .as_ref()
            .is_none_or(|sections| sections.contains(&section))
    };

    let setup = db::transaction(async |_| {
        let mut setup = find_or_create(&store).await?;

        if wants(Part::Payout) {
            update!(setup {
                main_address: &source.main_address
            })
            .await?;
        }

        if wants(Part::Tax) {
            update!(setup {
                tax_enabled: source.tax_enabled,
                tax_address: &source.tax_address,
                tax_percentage: source.tax_percentage,
            })
            .await?;
        }

        if wants(Part::Split) {
            update!(setup {
                split_enabled: source.split_enabled,
                splits: &*source.splits
            })
            .await?;
        }

        if wants(Part::Redirects) {
            update!(setup {
                redirect_url: &source.redirect_url
            })
            .await?;
        }

        if wants(Part::Webhook) {
            update!(setup {
                webhook_url: &source.webhook_url
            })
            .await?;
        }

        finish(&setup, user, &payments).await?;

        Ok(setup)
    })
    .await?;

    Ok(Json(SetupDetails::new(setup, &payments)))
}
