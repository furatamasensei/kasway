use laravel::hash::{self, Password};
use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::http::guards;
use crate::models::{AccessToken, User};
use crate::rules::Turnstile;
use crate::support::canonical;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    /// The Cloudflare Turnstile response.
    #[validate(required, Turnstile)]
    token: String,
}

pub async fn store(Valid(input): Valid<Login>) -> laravel::Result<Json<Value>> {
    let user = User::query().filter(User::email.eq(&input.email)).first().await?;
    let matches = match user.as_ref().and_then(|user| user.password.as_ref()) {
        Some(password) => hash::check(&input.password, password).await,
        // Take as long as a wrong password does, so the answer doesn't reveal who has an account.
        None => {
            hash::make(&input.password).await?;
            false
        }
    };

    let Some(user) = user.filter(|_| matches) else {
        invalid!(email => "These credentials do not match our records.");
    };

    Ok(Json(json!({
        "token": guards::issue_token(&user).await?,
        "is_admin": user.is_admin(),
        "onboarded": user.onboarded,
    })))
}

pub async fn destroy(request: Request) -> laravel::Result<NoContent> {
    let token = canonical::sha256(request.bearer_token().unwrap_or_default());

    AccessToken::query()
        .filter(AccessToken::token_hash.eq(token))
        .delete()
        .await?;

    Ok(NoContent)
}
