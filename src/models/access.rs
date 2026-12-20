use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::model::{BelongsTo, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[model]
pub struct AccessToken {
    pub id: u64,
    pub user_id: u64,
    pub store_id: Option<u64>,
    pub oauth_client_id: Option<u64>,
    pub scopes: Option<Json<Vec<ApiScope>>>,
    #[serde(skip)]
    pub token_hash: String,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model]
pub struct ApiKey {
    pub id: u64,
    #[serde(skip)]
    pub user_id: u64,
    pub name: String,
    pub prefix: String,
    #[serde(skip)]
    pub key_hash: String,
    pub scopes: Json<Vec<ApiScope>>,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ApiScope {
    #[serde(rename = "commerce:invoices:read")]
    InvoicesRead,
    #[serde(rename = "commerce:invoices:write")]
    InvoicesWrite,
    #[serde(rename = "commerce:subscriptions:read")]
    SubscriptionsRead,
    #[serde(rename = "commerce:subscriptions:write")]
    SubscriptionsWrite,
    #[serde(rename = "payments:read")]
    PaymentsRead,
    #[serde(rename = "payments:write")]
    PaymentsWrite,
    #[serde(rename = "webhooks:manage")]
    WebhooksManage,
    #[serde(rename = "metrics:read")]
    MetricsRead,
    #[serde(rename = "mcp:read")]
    McpRead,
    #[serde(rename = "mcp:stores:read")]
    McpStoresRead,
    #[serde(rename = "mcp:invoices:read")]
    McpInvoicesRead,
    #[serde(rename = "mcp:kpr1:read")]
    McpKpr1Read,
    #[serde(rename = "mcp:webhooks:read")]
    McpWebhooksRead,
    #[serde(rename = "mcp:subscriptions:read")]
    McpSubscriptionsRead,
}

pub struct ApiKeyPolicy;

#[policy]
impl ApiKeyPolicy {
    pub fn manage(user: &User, key: &ApiKey) -> Access {
        if user.id == key.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
