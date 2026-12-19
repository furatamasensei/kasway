mod bytes32;
pub mod canonical;
mod checkout_error;
pub mod countries;
pub mod fees;
pub mod webhook_url;

pub use bytes32::Bytes32;
pub use checkout_error::CheckoutError;

/// A prefixed identifier with `bytes` bytes of randomness, such as `inv_9f2c...`.
pub fn public_id(prefix: &str, bytes: usize) -> String {
    let mut random = vec![0; bytes];
    rand::fill(&mut random[..]);

    format!("{prefix}_{}", hex::encode(random))
}

/// Whether a value has the shape of a Kaspa address. The covenant compiler checks the checksum.
pub fn is_kaspa_address(value: &str) -> bool {
    let Some(payload) = value
        .strip_prefix("kaspatest:")
        .or_else(|| value.strip_prefix("kaspa:"))
    else {
        return false;
    };

    payload.len() >= 12
        && payload
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
}
