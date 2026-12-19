use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Store, StorePolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ChooseStore {
    #[validate(required)]
    store: String,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<ChooseStore>,
) -> laravel::Result<Json<Store>> {
    let store = Store::query()
        .filter(Store::public_id.eq(input.store))
        .first_or_fail()
        .await?;
    user.authorize(StorePolicy::manage, &store).await?;
    store.ensure_takes_payments()?;

    update!(user {
        default_store_id: store.id
    })
    .await?;

    Ok(Json(store))
}
