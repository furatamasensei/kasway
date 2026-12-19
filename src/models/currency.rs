use laravel::model::model;
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CurrencyKind {
    Fiat,
    Crypto,
}

#[model]
pub struct Currency {
    pub id: u64,
    #[column("type")]
    #[serde(rename = "type")]
    pub kind: CurrencyKind,
    pub code: String,
    pub name: String,
    pub symbol: String,
    pub country: Option<String>,
    pub locale: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
