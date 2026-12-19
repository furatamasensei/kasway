use laravel::http::Created;
use laravel::prelude::*;
use serde_json::{Value, json};

use super::signed;
use crate::actions::arbitration;
use crate::models::{DisputeCase, EvaluatorFeedback};

pub async fn store(request: Request) -> laravel::Result<Created<Value>> {
    let case = arbitration::open_case(&signed(&request)?).await?;

    Ok(Created(details(case).await?))
}

pub async fn show(dispute_case: DisputeCase) -> laravel::Result<Json<Value>> {
    Ok(Json(details(dispute_case).await?))
}

/// Rate the evaluator once the case has settled.
pub async fn feedback(dispute_case: DisputeCase, request: Request) -> laravel::Result<Created<EvaluatorFeedback>> {
    Ok(Created(
        arbitration::submit_feedback(&dispute_case, &signed(&request)?).await?,
    ))
}

pub(super) async fn details(mut case: DisputeCase) -> laravel::Result<Value> {
    case.load((DisputeCase::engagement, DisputeCase::invoice)).await?;

    let mut body = serde_json::to_value(case.without_relations())?;
    body["engagement"] = json!(case.engagement.public_id);
    body["invoice"] = json!(case.invoice.public_id);
    body["fee_sompi"] = json!(case.engagement.fee_sompi);

    Ok(body)
}
