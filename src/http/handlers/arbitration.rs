//! Evaluator protocol v1. Every change is a payload its author signed, so nothing here
//! needs an account.

use laravel::prelude::*;
use serde::de::DeserializeOwned;

pub mod cases;
pub mod decisions;
pub mod engagements;
pub mod evaluators;
pub mod messages;
pub mod settlements;

/// Read a signed payload from the raw body, because middleware that trims strings would break
/// the signature.
pub(super) fn signed<T: DeserializeOwned>(request: &Request) -> laravel::Result<T> {
    let body = request.content().or_abort(400)?;

    serde_json::from_slice(body.as_ref()).map_err(|error| laravel::Error::new(422, error))
}
