use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{ApiKey, ApiKeyPolicy, ApiScope, User};
use crate::support::canonical;

pub mod rotation;

#[laravel::input]
#[validate(authenticated)]
pub struct NewKey {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, distinct)]
    scopes: Vec<ApiScope>,
    expires_at: Option<Timestamp>,
}

/// A key with its secret, which is only ever shown here.
#[derive(Serialize)]
pub struct Issued {
    #[serde(flatten)]
    key: ApiKey,
    plain_text: String,
}

/// The parts of a new key: what it looks like in a list, and the whole secret.
fn generate() -> (String, String) {
    let prefix = format!("ksw_{}", laravel::str::random(12));
    let plain_text = format!("{prefix}_{}", laravel::str::random(43));

    (prefix, plain_text)
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Paginator<ApiKey>>> {
    Ok(Json(
        ApiKey::query()
            .filter(ApiKey::user_id.eq(user.id))
            .order_by(ApiKey::id.desc())
            .paginate(50)
            .await?,
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewKey>,
) -> laravel::Result<Created<Issued>> {
    if input.expires_at.is_some_and(|at| at.is_past()) {
        invalid!(expires_at => "The key must expire in the future.");
    }

    let (prefix, plain_text) = generate();
    let key = create!(ApiKey {
        user: &user,
        name: input.name,
        prefix,
        key_hash: canonical::sha256(&plain_text),
        scopes: input.scopes,
        expires_at: input.expires_at,
    })
    .await?;

    Ok(Created(Issued { key, plain_text }))
}

pub async fn show(Authenticated(user): Authenticated<User>, api_key: ApiKey) -> laravel::Result<Json<ApiKey>> {
    user.authorize(ApiKeyPolicy::manage, &api_key).await?;

    Ok(Json(api_key))
}

/// Revoke a key. It stays listed, so its owner can see when it stopped working.
pub async fn destroy(Authenticated(user): Authenticated<User>, mut api_key: ApiKey) -> laravel::Result<NoContent> {
    user.authorize(ApiKeyPolicy::manage, &api_key).await?;

    if api_key.revoked_at.is_none() {
        update!(api_key {
            revoked_at: laravel::now()
        })
        .await?;
    }

    Ok(NoContent)
}
