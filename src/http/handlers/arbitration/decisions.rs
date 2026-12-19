use laravel::prelude::*;
use serde_json::Value;

use super::{cases, signed};
use crate::actions::arbitration;
use crate::models::DisputeCase;

/// Publish the hash of a decision before anyone knows what it is.
pub async fn commit(dispute_case: DisputeCase, request: Request) -> laravel::Result<Json<Value>> {
    let case = arbitration::commit_decision(&dispute_case, &signed(&request)?).await?;

    Ok(Json(cases::details(case).await?))
}

pub async fn reveal(dispute_case: DisputeCase, request: Request) -> laravel::Result<Json<Value>> {
    let case = arbitration::reveal_decision(&dispute_case, &signed(&request)?).await?;

    Ok(Json(cases::details(case).await?))
}
