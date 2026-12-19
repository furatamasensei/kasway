use laravel::container::Inject;
use laravel::prelude::*;

use crate::services::intent_signer::{IntentSigner, PublicKey};

/// The keys that sign payment intents, so wallets and auditors can check them offline.
pub async fn index(signer: Inject<IntentSigner>) -> Json<[PublicKey; 1]> {
    Json([signer.public_key()])
}
