//! Validation rules Laravel doesn't ship.

use laravel::http::client;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde::Deserialize;

use crate::config::services;
use crate::support::{self, fees, webhook_url};

const TURNSTILE_URL: &str = "https://challenges.cloudflare.com/turnstile/v0/siteverify";

pub struct KaspaAddress;

impl ValidationRule for KaspaAddress {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(address) if !support::is_kaspa_address(address) => {
                Err(field.reject("The :attribute must be a Kaspa address."))
            }
            _ => Ok(()),
        }
    }
}

/// A percentage the payout split can express exactly.
pub struct TwoDecimals;

impl ValidationRule for TwoDecimals {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let percentage = field.value.and_then(|value| value.deserialize::<f64>().ok());

        match percentage {
            Some(percentage) if fees::percentage_to_bps(percentage).is_none() => {
                Err(field.reject("The :attribute must have at most two decimals."))
            }
            _ => Ok(()),
        }
    }
}

pub struct WebhookUrl;

impl ValidationRule for WebhookUrl {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(url) = field.value.and_then(|value| value.as_str()) else {
            return Ok(());
        };

        match webhook_url::resolve(url).await {
            Ok(_) => Ok(()),
            Err(reason) => Err(field.reject(format!("The :attribute {reason}."))),
        }
    }
}

/// A Cloudflare Turnstile token. Not checked outside production when no secret is set.
pub struct Turnstile;

#[derive(Deserialize)]
struct Verification {
    success: bool,
}

impl ValidationRule for Turnstile {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let config = laravel::config();
        let failed = || field.reject("Captcha validation failed.");

        let Some(secret) = &config.section::<services::Turnstile>().secret else {
            return if config.app.env.is_production() {
                Err(failed())
            } else {
                Ok(())
            };
        };

        let token = field.value.and_then(|value| value.as_str()).unwrap_or_default();
        let verification: Verification = client::post(TURNSTILE_URL)
            .form([("secret", secret.as_str()), ("response", token)])
            .ensure_successful()
            .await?
            .json()?;

        if verification.success { Ok(()) } else { Err(failed()) }
    }
}
