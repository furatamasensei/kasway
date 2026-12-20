use hmac::{Hmac, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

const SIGNATURE_PREFIX: &str = "sha256=";

pub fn compute_webhook_signature(secret: &str, timestamp: &str, body: &[u8]) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(body);
    format!("{SIGNATURE_PREFIX}{}", hex::encode(mac.finalize().into_bytes()))
}

pub fn verify_webhook_signature(
    secret: &str,
    timestamp: &str,
    body: &[u8],
    signature: &str,
    max_age_secs: Option<i64>,
    now_secs: Option<i64>,
) -> bool {
    if secret.is_empty() || timestamp.is_empty() || signature.is_empty() {
        return false;
    }
    let Some(provided_hex) = signature.strip_prefix(SIGNATURE_PREFIX) else {
        return false;
    };
    if provided_hex.len() != 64 || !provided_hex.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return false;
    }

    if let Some(max_age) = max_age_secs
        && max_age > 0
    {
        let Ok(parsed) = timestamp.parse::<i64>() else {
            return false;
        };
        if parsed < 0 {
            return false;
        }
        let now = now_secs.unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0)
        });
        if (now - parsed).abs() > max_age {
            return false;
        }
    }

    let expected = compute_webhook_signature(secret, timestamp, body);
    let expected_hex = &expected[SIGNATURE_PREFIX.len()..];
    provided_hex.as_bytes().ct_eq(expected_hex.as_bytes()).into()
}
