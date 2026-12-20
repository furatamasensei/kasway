use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};
use url::Url;

use crate::models::{OAuthClient, OAuthClientPolicy, User};
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct NewOAuthClient {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, distinct)]
    redirect_uris: Vec<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditOAuthClient {
    #[validate(required, max_length(120))]
    name: Sometimes<String>,
    #[validate(required, distinct)]
    redirect_uris: Sometimes<Vec<String>>,
}

/// Validates that a redirect URI is absolute `https://` (or loopback `http://`),
/// has no fragment, and contains no wildcard characters.
pub fn validate_redirect_uri(raw: &str) -> Result<String, &'static str> {
    if raw.contains('*') {
        return Err("must not contain wildcards");
    }

    let parsed = Url::parse(raw).map_err(|_| "must be a valid absolute URL")?;
    if parsed.fragment().is_some() {
        return Err("must not contain a URL fragment");
    }

    let is_loopback_http =
        parsed.scheme() == "http" && matches!(parsed.host_str(), Some("localhost" | "127.0.0.1" | "::1"));
    if parsed.scheme() != "https" && !is_loopback_http {
        return Err("must use https:// (or http://localhost for local development)");
    }

    Ok(raw.to_owned())
}

fn ensure_valid_redirect_uris(uris: &[String]) -> laravel::Result<()> {
    if uris.is_empty() {
        invalid!(redirect_uris => "Provide at least one redirect URI.");
    }
    for uri in uris {
        if let Err(reason) = validate_redirect_uri(uri) {
            invalid!(redirect_uris => format!("Invalid redirect URI '{uri}': {reason}."));
        }
    }
    Ok(())
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<OAuthClient>>> {
    Ok(Json(
        OAuthClient::query()
            .filter(OAuthClient::user_id.eq(user.id))
            .order_by(OAuthClient::id.desc())
            .get()
            .await?,
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewOAuthClient>,
) -> laravel::Result<Created<OAuthClient>> {
    ensure_valid_redirect_uris(&input.redirect_uris)?;

    let client = create!(OAuthClient {
        user: &user,
        client_id: support::public_id("kwo", 24),
        name: input.name,
        redirect_uris: input.redirect_uris,
    })
    .await?;

    Ok(Created(client))
}

async fn find_client(client_id: &str) -> laravel::Result<OAuthClient> {
    OAuthClient::query()
        .filter(OAuthClient::client_id.eq(client_id))
        .first()
        .await?
        .or_abort(404)
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(client_id): Params<String>,
) -> laravel::Result<Json<OAuthClient>> {
    let oauth_client = find_client(&client_id).await?;
    user.authorize(OAuthClientPolicy::manage, &oauth_client).await?;

    Ok(Json(oauth_client))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(client_id): Params<String>,
    Valid(input): Valid<EditOAuthClient>,
) -> laravel::Result<Json<OAuthClient>> {
    let mut oauth_client = find_client(&client_id).await?;
    user.authorize(OAuthClientPolicy::manage, &oauth_client).await?;

    if let Some(redirect_uris) = input.redirect_uris.present() {
        ensure_valid_redirect_uris(redirect_uris)?;
        update!(oauth_client { redirect_uris }).await?;
    }

    if let Some(name) = input.name.present() {
        update!(oauth_client { name }).await?;
    }

    Ok(Json(oauth_client))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(client_id): Params<String>,
) -> laravel::Result<NoContent> {
    let mut oauth_client = find_client(&client_id).await?;
    user.authorize(OAuthClientPolicy::manage, &oauth_client).await?;

    if oauth_client.revoked_at.is_none() {
        update!(oauth_client {
            revoked_at: laravel::now()
        })
        .await?;
    }

    Ok(NoContent)
}
