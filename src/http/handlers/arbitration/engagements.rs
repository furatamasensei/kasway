use laravel::http::Created;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::Value;

use super::signed;
use crate::actions::{arbitration, settlements};
use crate::models::{EvaluatorEngagement, EvaluatorQuote, PartyRole, PaymentIntent};

#[laravel::input]
#[validate(anyone)]
pub struct ProposedDispute {
    #[validate(required)]
    role: PartyRole,
}

#[laravel::input]
#[validate(anyone)]
pub struct SignedDispute {
    #[validate(required)]
    role: PartyRole,
    #[validate(required)]
    participant_signature: String,
    #[validate(required)]
    fee_signature: String,
}

/// An evaluator's price for one invoice.
pub async fn quote(request: Request) -> laravel::Result<Created<EvaluatorQuote>> {
    Ok(Created(arbitration::issue_quote(&signed(&request)?).await?))
}

pub async fn store(request: Request) -> laravel::Result<Created<EvaluatorEngagement>> {
    Ok(Created(arbitration::accept_engagement(&signed(&request)?).await?))
}

pub async fn show(mut evaluator_engagement: EvaluatorEngagement) -> laravel::Result<Json<EvaluatorEngagement>> {
    evaluator_engagement.load(EvaluatorEngagement::profile).await?;

    Ok(Json(evaluator_engagement))
}

pub async fn draft_dispute(
    engagement: EvaluatorEngagement,
    Valid(input): Valid<ProposedDispute>,
) -> laravel::Result<Json<Value>> {
    let invoice = engagement.invoice().first_or_fail().await?;

    Ok(Json(
        settlements::draft_dispute(&invoice, participant(input.role)?).await?,
    ))
}

/// Move the escrow into the dispute covenant.
pub async fn dispute(
    engagement: EvaluatorEngagement,
    Valid(input): Valid<SignedDispute>,
) -> laravel::Result<Json<PaymentIntent>> {
    let invoice = engagement.invoice().first_or_fail().await?;
    let role = participant(input.role)?;
    let intent = settlements::open_dispute(&invoice, role, &input.participant_signature, &input.fee_signature).await?;

    Ok(Json(intent))
}

fn participant(role: PartyRole) -> laravel::Result<PartyRole> {
    if role == PartyRole::Evaluator {
        invalid!(role => "Only the customer or the seller can open a dispute.");
    }

    Ok(role)
}
