use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{AccessToken, ApiKey, ApiScope, OAuthClient, Store, User};
use crate::support::canonical;

/// Scope attached to the request by [`ApiTokens`] when authenticating with a `kwt_*` token.
#[derive(Clone, Debug)]
pub struct TokenScope {
    pub store_id: Option<u64>,
    pub scopes: Option<Vec<ApiScope>>,
}

/// Signs merchants in with a bearer token (`kwt_*`) or an API key (`ksw_*`).
/// Only the credential's SHA-256 hash is stored.
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let header_key = request
            .header("x-api-key")
            .or_else(|| request.header("x-kasway-api-key"))
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);

        let bearer = request
            .bearer_token()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);

        let (secret, is_api_key) = match (bearer, header_key) {
            (Some(token), _) => {
                let is_key = token.starts_with("ksw_");
                (token, is_key)
            }
            (None, Some(key)) => (key, true),
            (None, None) => return Ok(None),
        };

        let recently = laravel::now().minus(1.minutes()).timestamp();

        if is_api_key {
            let api_key = ApiKey::query()
                .filter(ApiKey::key_hash.eq(canonical::sha256(&secret)))
                .with(ApiKey::user)
                .first()
                .await?;

            let Some(mut api_key) =
                api_key.filter(|key| key.revoked_at.is_none() && !key.expires_at.is_some_and(|at| at.is_past()))
            else {
                return Ok(None);
            };

            if api_key.last_used_at.is_none_or(|at| at < recently) {
                update!(api_key {
                    last_used_at: laravel::now()
                })
                .await?;
            }

            return Ok(Some(User::clone(&api_key.user)));
        }

        let token = AccessToken::query()
            .filter(AccessToken::token_hash.eq(canonical::sha256(&secret)))
            .with(AccessToken::user)
            .first()
            .await?;

        let Some(mut token) = token.filter(|token| !token.expires_at.is_some_and(|at| at.is_past())) else {
            return Ok(None);
        };

        if token.last_used_at.is_none_or(|at| at < recently) {
            update!(token {
                last_used_at: laravel::now()
            })
            .await?;
        }

        request.extensions_mut().insert(TokenScope {
            store_id: token.store_id,
            scopes: token.scopes.as_ref().map(|scopes| scopes.0.clone()),
        });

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

/// Create a store-scoped OAuth token for a user. Shown once and hashed at rest.
pub async fn issue_store_token(
    user: &User,
    store: &Store,
    client: &OAuthClient,
    scopes: Vec<ApiScope>,
) -> laravel::Result<String> {
    let token = format!("kwt_{}", laravel::str::random(48));

    create!(AccessToken {
        user,
        store_id: Some(store.id),
        oauth_client_id: Some(client.id),
        scopes: Some(laravel::db::Json(scopes)),
        token_hash: canonical::sha256(&token),
    })
    .await?;

    Ok(token)
}
