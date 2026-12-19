use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier};
use laravel::config::Section;
use laravel::container::singleton;
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::kasway::Payments;
use crate::support::canonical;

pub const ALGORITHM: &str = "ed25519";

/// The DER header of an Ed25519 public key (RFC 8410).
const SPKI_HEADER: [u8; 12] = [0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00];

/// Signs what wallets verify: payment intents and finalize receipts.
pub struct IntentSigner {
    key: SigningKey,
    key_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicKey {
    key_id: String,
    alg: &'static str,
    public_key: String,
    public_key_pem: String,
}

#[singleton]
async fn intent_signer(config: Section<Payments>) -> laravel::Result<IntentSigner> {
    Ok(IntentSigner::new(config.signing_seed(), config.signing_key_id.clone()))
}

impl IntentSigner {
    pub fn new(seed: [u8; 32], key_id: String) -> Self {
        Self {
            key: SigningKey::from_bytes(&seed),
            key_id,
        }
    }

    /// Add a `signature` over the canonical JSON of everything else.
    pub fn sign(&self, mut document: Value) -> Value {
        let signature = self.key.sign(canonical::json(&document).as_bytes());

        document["signature"] = json!({
            "alg": ALGORITHM,
            "keyId": self.key_id,
            "value": BASE64.encode(signature.to_bytes()),
        });

        document
    }

    pub fn verifies(&self, document: &Value) -> bool {
        let mut unsigned = document.clone();
        let Some(signature) = unsigned
            .as_object_mut()
            .and_then(|fields| fields.shift_remove("signature"))
        else {
            return false;
        };

        signature["value"]
            .as_str()
            .and_then(|value| BASE64.decode(value).ok())
            .and_then(|bytes| Signature::from_slice(&bytes).ok())
            .is_some_and(|signature| {
                self.key
                    .verifying_key()
                    .verify(canonical::json(&unsigned).as_bytes(), &signature)
                    .is_ok()
            })
    }

    pub fn public_key(&self) -> PublicKey {
        let bytes = self.key.verifying_key().to_bytes();
        let der = [SPKI_HEADER.as_slice(), &bytes].concat();

        PublicKey {
            key_id: self.key_id.clone(),
            alg: ALGORITHM,
            public_key: BASE64.encode(bytes),
            public_key_pem: format!(
                "-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----",
                BASE64.encode(der)
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_document_no_longer_verifies() {
        let signer = IntentSigner::new([9; 32], "key-1".to_owned());
        let mut document = signer.sign(json!({ "b": 1, "a": { "d": "10", "c": null } }));

        assert!(signer.verifies(&document));

        document["b"] = json!(2);

        assert!(!signer.verifies(&document));
    }
}
