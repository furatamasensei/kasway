use laravel::db;
use laravel::hash::Password;
use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;

use crate::actions::stores;
use crate::models::User;
use crate::rules::Turnstile;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(bail, required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, min_length(8))]
    password: Password,
    /// The Cloudflare Turnstile response.
    #[validate(required, Turnstile)]
    token: String,
}

pub async fn store(Valid(input): Valid<Register>) -> laravel::Result<Created<User>> {
    let user = db::transaction(async |_| {
        let mut user = create!(User {
            name: input.name,
            email: input.email,
            password: input.password
        })
        .await?;
        stores::create_included(&mut user).await?;

        Ok(user)
    })
    .await?;

    Ok(Created(user))
}
