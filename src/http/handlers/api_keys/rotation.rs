use laravel::http::Created;
use laravel::model::update;
use laravel::prelude::*;

use super::{Issued, generate};
use crate::models::{ApiKey, ApiKeyPolicy, User};
use crate::support::canonical;

/// Replace a key's secret. The old one stops working right away.
pub async fn store(Authenticated(user): Authenticated<User>, mut api_key: ApiKey) -> laravel::Result<Created<Issued>> {
    user.authorize(ApiKeyPolicy::manage, &api_key).await?;

    let (prefix, plain_text) = generate();
    update!(api_key {
        prefix,
        key_hash: canonical::sha256(&plain_text),
        last_used_at: None,
        revoked_at: None,
    })
    .await?;

    Ok(Created(Issued {
        key: api_key,
        plain_text,
    }))
}
