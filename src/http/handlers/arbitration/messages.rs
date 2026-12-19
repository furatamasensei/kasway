use laravel::http::Created;
use laravel::prelude::*;

use super::signed;
use crate::actions::arbitration;
use crate::models::{DisputeCase, DisputeMessage};

/// The encrypted conversation of a case, in order. Only its parties can read it.
pub async fn index(dispute_case: DisputeCase) -> laravel::Result<Json<Vec<DisputeMessage>>> {
    Ok(Json(
        dispute_case.messages().order_by(DisputeMessage::sequence).get().await?,
    ))
}

pub async fn store(dispute_case: DisputeCase, request: Request) -> laravel::Result<Created<DisputeMessage>> {
    Ok(Created(
        arbitration::append_message(&dispute_case, &signed(&request)?).await?,
    ))
}
