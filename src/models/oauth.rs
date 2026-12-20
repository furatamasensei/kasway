use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{ApiScope, Store, User};

#[model(table = "oauth_clients", route_key = "client_id")]
pub struct OAuthClient {
    #[serde(skip)]
    pub id: u64,
    #[serde(skip)]
    pub user_id: u64,
    pub client_id: String,
    pub name: String,
    pub redirect_uris: Json<Vec<String>>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl OAuthClient {
    pub fn allows_redirect_uri(&self, uri: &str) -> bool {
        self.redirect_uris.0.iter().any(|allowed| allowed == uri)
    }

    pub fn is_active(&self) -> bool {
        self.revoked_at.is_none()
    }
}

#[model(table = "oauth_authorization_codes")]
pub struct OAuthAuthorizationCode {
    pub id: u64,
    pub oauth_client_id: u64,
    pub user_id: u64,
    pub store_id: u64,
    #[serde(skip)]
    pub code_hash: String,
    pub redirect_uri: String,
    #[serde(skip)]
    pub code_challenge: String,
    pub code_challenge_method: String,
    pub scopes: Json<Vec<ApiScope>>,
    pub webhook_url: Option<String>,
    pub expires_at: Timestamp,
    pub used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "oauth_client_id")]
    pub client: BelongsTo<OAuthClient>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub store: BelongsTo<Store>,
}

pub struct OAuthClientPolicy;

#[policy]
impl OAuthClientPolicy {
    pub fn manage(user: &User, client: &OAuthClient) -> Access {
        if user.id == client.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
