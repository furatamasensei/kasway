use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use url::Url;

use crate::http::guards;
use crate::models::{
    ApiScope, OAuthAuthorizationCode, OAuthClient, Store, StorePolicy, User, WebhookEndpoint, WebhookEventType,
};
use crate::rules::WebhookUrl;
use crate::support::canonical;

const CODE_TTL_MINUTES: i64 = 5;

const DEFAULT_WEBHOOK_EVENTS: &[WebhookEventType] = &[
    WebhookEventType::InvoiceCreated,
    WebhookEventType::InvoicePaid,
    WebhookEventType::InvoiceExpired,
    WebhookEventType::InvoiceCancelled,
    WebhookEventType::PaymentConfirmed,
    WebhookEventType::InvoiceRefunded,
];

fn default_scopes() -> Vec<ApiScope> {
    vec![ApiScope::InvoicesRead, ApiScope::InvoicesWrite]
}

#[laravel::input]
#[validate(authenticated)]
pub struct AuthorizeInput {
    #[validate(required)]
    client_id: String,
    #[validate(required, max_length(2048))]
    redirect_uri: String,
    #[validate(required, min_length(43), max_length(128))]
    code_challenge: String,
    #[validate(required)]
    code_challenge_method: String,
    #[validate(required)]
    store_id: String,
    #[validate(distinct)]
    scopes: Option<Vec<ApiScope>>,
    #[validate(max_length(512))]
    state: Option<String>,
    #[validate(max_length(2048), WebhookUrl)]
    webhook_url: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct TokenInput {
    #[validate(required)]
    grant_type: String,
    #[validate(required)]
    code: String,
    #[validate(required)]
    client_id: String,
    #[validate(required, max_length(2048))]
    redirect_uri: String,
    #[validate(required, min_length(43), max_length(128))]
    code_verifier: String,
}

#[derive(Serialize)]
pub struct AuthorizeResponse {
    redirect_url: String,
}

fn compute_s256_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

fn build_redirect_url(base: &str, params: &[(&str, &str)]) -> laravel::Result<String> {
    let mut url = Url::parse(base).map_err(|_| laravel::Error::msg("Invalid redirect URI."))?;
    {
        let mut pairs = url.query_pairs_mut();
        for (key, value) in params {
            pairs.append_pair(key, value);
        }
    }
    Ok(url.to_string())
}

fn scope_string(scopes: &[ApiScope]) -> String {
    scopes
        .iter()
        .filter_map(|scope| serde_json::to_value(scope).ok())
        .filter_map(|value| value.as_str().map(str::to_owned))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Parses space-delimited OAuth scopes into [`ApiScope`] values.
pub fn parse_scopes(raw: Option<&str>) -> Result<Vec<ApiScope>, String> {
    let Some(raw) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(default_scopes());
    };

    let mut out = Vec::new();
    for part in raw.split_whitespace() {
        let scope: ApiScope = serde_json::from_value(Value::String(part.to_owned()))
            .map_err(|_| format!("Unknown scope '{part}'."))?;
        if !out.contains(&scope) {
            out.push(scope);
        }
    }

    Ok(out)
}

/// Issues a short-lived single-use authorization code for an authenticated merchant
/// and returns the validated partner redirect URL.
pub async fn authorize(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<AuthorizeInput>,
) -> laravel::Result<Json<AuthorizeResponse>> {
    if input.code_challenge_method != "S256" {
        invalid!(code_challenge_method => "Only S256 PKCE is supported.");
    }

    let Some(client) = OAuthClient::query()
        .filter(OAuthClient::client_id.eq(&input.client_id))
        .first()
        .await?
        .filter(OAuthClient::is_active)
    else {
        invalid!(client_id => "Unknown or revoked OAuth client.");
    };

    if !client.allows_redirect_uri(&input.redirect_uri) {
        invalid!(redirect_uri => "Redirect URI does not match any registered URI for this client.");
    }

    let store = Store::query()
        .filter(Store::public_id.eq(&input.store_id))
        .first()
        .await?
        .or_abort(404)?;
    user.authorize(StorePolicy::manage, &store).await?;

    let scopes = match input.scopes {
        Some(scopes) if !scopes.is_empty() => scopes,
        _ => default_scopes(),
    };

    let webhook_url = input
        .webhook_url
        .map(|url| url.trim().to_owned())
        .filter(|url| !url.is_empty());

    let code = format!("kwc_{}", laravel::str::random(48));
    create!(OAuthAuthorizationCode {
        oauth_client_id: client.id,
        user: &user,
        store: &store,
        code_hash: canonical::sha256(&code),
        redirect_uri: input.redirect_uri.clone(),
        code_challenge: input.code_challenge,
        code_challenge_method: "S256".to_owned(),
        scopes,
        webhook_url,
        expires_at: laravel::now().plus(CODE_TTL_MINUTES.minutes()),
    })
    .await?;

    let mut params = vec![("code", code.as_str())];
    if let Some(state) = input.state.as_deref().filter(|s| !s.is_empty()) {
        params.push(("state", state));
    }

    Ok(Json(AuthorizeResponse {
        redirect_url: build_redirect_url(&input.redirect_uri, &params)?,
    }))
}

/// Exchanges a single-use PKCE authorization code for a store-scoped `kwt_...` token
/// and an optional one-time `webhook_secret`.
pub async fn token(Valid(input): Valid<TokenInput>) -> laravel::Result<Json<Value>> {
    if input.grant_type != "authorization_code" {
        invalid!(grant_type => "Only authorization_code grant is supported.");
    }

    let code_hash = canonical::sha256(&input.code);
    let expected_challenge = compute_s256_challenge(&input.code_verifier);

    let payload = db::transaction(async |_| {
        let Some(auth_code) = OAuthAuthorizationCode::query()
            .filter(OAuthAuthorizationCode::code_hash.eq(&code_hash))
            .with((
                OAuthAuthorizationCode::client,
                OAuthAuthorizationCode::user,
                OAuthAuthorizationCode::store,
            ))
            .first()
            .await?
        else {
            laravel::abort!(400, "Invalid authorization code.");
        };

        if auth_code.used_at.is_some() || auth_code.expires_at.is_past() {
            laravel::abort!(400, "Authorization code has expired or already been used.");
        }

        if !auth_code.client.is_active() || auth_code.client.client_id != input.client_id {
            laravel::abort!(400, "Invalid or revoked OAuth client.");
        }

        if auth_code.redirect_uri != input.redirect_uri {
            laravel::abort!(400, "Redirect URI does not match authorization request.");
        }

        if canonical::sha256(&expected_challenge) != canonical::sha256(&auth_code.code_challenge) {
            laravel::abort!(400, "PKCE verification failed.");
        }

        // Atomic single-use claim prevents concurrent double-exchange.
        let claimed = OAuthAuthorizationCode::query()
            .filter(OAuthAuthorizationCode::id.eq(auth_code.id))
            .filter(OAuthAuthorizationCode::used_at.is_null())
            .update()
            .used_at(Some(laravel::now().timestamp()))
            .await?;

        if claimed == 0 {
            laravel::abort!(400, "Authorization code has already been used.");
        }

        let scopes = auth_code.scopes.0.clone();
        let access_token = guards::issue_store_token(
            &auth_code.user,
            &auth_code.store,
            &auth_code.client,
            scopes.clone(),
        )
        .await?;

        let mut body = json!({
            "access_token": access_token,
            "token_type": "bearer",
            "store_id": auth_code.store.public_id,
            "scope": scope_string(&scopes),
        });

        if let Some(webhook_url) = auth_code.webhook_url.as_deref() {
            let webhook_secret = format!("whsec_{}", laravel::str::random(48));
            create!(WebhookEndpoint {
                store: &*auth_code.store,
                url: webhook_url,
                events: DEFAULT_WEBHOOK_EVENTS.to_vec(),
                secret: &webhook_secret,
            })
            .await?;
            body["webhook_secret"] = json!(webhook_secret);
        }

        Ok(body)
    })
    .await?;

    Ok(Json(payload))
}
