use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{AccessToken, User};
use crate::support::canonical;

/// Signs merchants in with a bearer token. Only the token's hash is stored.
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let token = AccessToken::query()
            .filter(AccessToken::token_hash.eq(canonical::sha256(token)))
            .with(AccessToken::user)
            .first()
            .await?;

        let Some(mut token) = token.filter(|token| !token.expires_at.is_some_and(|at| at.is_past())) else {
            return Ok(None);
        };

        let recently = laravel::now().minus(1.minutes()).timestamp();

        if token.last_used_at.is_none_or(|at| at < recently) {
            update!(token {
                last_used_at: laravel::now()
            })
            .await?;
        }

        Ok(Some(User::clone(&token.user)))
    }
}

/// Create a token for a user. It's shown once and can't be read back.
pub async fn issue_token(user: &User) -> laravel::Result<String> {
    let token = format!("kwt_{}", laravel::str::random(48));

    create!(AccessToken {
        user,
        token_hash: canonical::sha256(&token)
    })
    .await?;

    Ok(token)
}
