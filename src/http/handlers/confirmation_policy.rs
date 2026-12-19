use laravel::model::update;
use laravel::prelude::*;

use crate::models::{ConfirmationPolicy, User};

pub async fn show(Authenticated(user): Authenticated<User>) -> Json<ConfirmationPolicy> {
    Json(user.effective_confirmation_policy())
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(policy): Valid<ConfirmationPolicy>,
) -> laravel::Result<Json<ConfirmationPolicy>> {
    update!(user {
        confirmation_policy: &policy
    })
    .await?;

    Ok(Json(policy))
}
