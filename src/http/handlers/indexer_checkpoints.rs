use laravel::prelude::*;

use crate::models::IndexerCheckpoint;

/// How far the chain observer has read.
pub async fn index() -> laravel::Result<Json<Vec<IndexerCheckpoint>>> {
    Ok(Json(
        IndexerCheckpoint::query()
            .order_by(IndexerCheckpoint::network)
            .get()
            .await?,
    ))
}
