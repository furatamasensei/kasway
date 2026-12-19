use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Image,
    Video,
}

#[model(table = "media")]
pub struct Media {
    pub id: u64,
    #[serde(skip)]
    pub user_id: u64,
    pub path: String,
    pub kind: MediaKind,
    pub size: i64,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub duration: Option<f64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct MediaPolicy;

#[policy]
impl MediaPolicy {
    pub fn delete(user: &User, media: &Media) -> Access {
        if user.id == media.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
