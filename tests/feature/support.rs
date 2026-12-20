use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use app::http::guards;
use app::models::{Store, StoreSetup};
use app::services::kaspa_node::{Block, Clock, KaspaNode, NodeError, Unspent};
use async_trait::async_trait;
use kasway_covenant::{KeeperKey, Prefix};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

pub const KAS: i64 = 100_000_000;

/// The app with a platform fee address and keys for the keeper and the development arbiter.
pub fn kasway() -> Application {
    app::testing::configure()
        .with_env("ADMIN_EMAILS", "admin@example.com")
        .with_env("COVENANT_ARBITER_SECRET", "09".repeat(32))
        .with_env("COVENANT_KEEPER_FEE_SECRET", "08".repeat(32))
        .with_env("INTERNAL_API_TOKEN", "internal-token")
        .with_env("KASWAY_PLATFORM_FEE_ADDRESS", address(&key(7)))
        .create()
}

pub fn key(byte: u8) -> KeeperKey {
    KeeperKey::from_secret_bytes(&[byte; 32]).unwrap()
}

pub fn address(key: &KeeperKey) -> String {
    key.address(Prefix::Testnet).to_string()
}

pub fn customer() -> KeeperKey {
    key(3)
}

pub fn merchant() -> KeeperKey {
    key(4)
}

/// Sign a hash from a draft, like a wallet does.
pub fn sign(key: &KeeperKey, draft: Value, hash: &str) -> String {
    let mut sighash = [0; 32];
    hex::decode_to_slice(draft[hash].as_str().unwrap(), &mut sighash).unwrap();

    hex::encode(key.sign_sighash(&sighash).unwrap())
}

/// A merchant who can take payments, and their token.
pub async fn store() -> laravel::Result<(Store, String)> {
    let store = Store::factory().create().await?;
    create!(StoreSetup::factory() { store: &store, main_address: address(&merchant()) }).await?;

    let user = store.user().first_or_fail().await?;
    let token = guards::issue_token(&user).await?;

    Ok((store, token))
}

pub async fn invoice(app: &Application, store: &Store, token: &str) -> String {
    let response = app
        .post(format!("/api/stores/{}/invoices", store.public_id))
        .token(token)
        .json(json!({ "items": [{ "name": "Widget", "quantity": 1, "unit_amount": 5 * KAS }] }))
        .await;
    response.assert_created();

    response.json()["public_id"].as_str().unwrap().to_owned()
}

/// Finalize an invoice's escrow, pay it, and let the observer see it settle.
pub async fn fund(app: &Application, node: &FakeNode, invoice: &str, tx_id: &str) {
    let receipt = app
        .post(format!("/api/checkout/invoices/{invoice}/finalization"))
        .json(json!({ "refund_address": address(&customer()) }))
        .await;
    receipt.assert_ok();

    let escrow = receipt.json()["covenantAddress"].as_str().unwrap().to_owned();
    let amount = receipt.json()["amountSompi"].as_str().unwrap().parse().unwrap();
    node.pay(&escrow, tx_id, amount);

    app.post(format!("/api/checkout/invoices/{invoice}/payments"))
        .json(json!({ "tx_id": tx_id }))
        .await
        .assert_ok()
        .assert_json_path("status", "submitted");
    app.job(app::jobs::ObservePayments).await.assert_succeeded();
}

/// A node whose chain is whatever the test says it is.
#[derive(Default)]
pub struct FakeNode {
    unspent: Mutex<HashMap<String, Vec<Unspent>>>,
    pub submitted: Mutex<Vec<Value>>,
    /// Refuse the next transaction, like a node does when a covenant's script fails.
    pub refuses: AtomicBool,
}

impl FakeNode {
    /// A node where the keeper, the customer, and the merchant can pay network fees.
    pub fn swap_into(app: &Application) -> Arc<Self> {
        let node = Arc::new(Self::default());

        for (n, owner) in [key(8), customer(), merchant()].iter().enumerate() {
            node.pay(&address(owner), &format!("{n:064x}"), 50 * KAS);
        }

        app.swap_as(Arc::clone(&node) as Arc<dyn KaspaNode>);

        node
    }

    pub fn pay(&self, address: &str, tx_id: &str, amount: i64) {
        self.pay_at_daa(address, tx_id, amount, Some(1_000));
    }

    pub fn pay_at_daa(&self, address: &str, tx_id: &str, amount: i64, block_daa_score: Option<i64>) {
        self.unspent
            .lock()
            .unwrap()
            .entry(address.to_owned())
            .or_default()
            .push(Unspent {
                transaction_id: tx_id.to_owned(),
                index: 0,
                amount,
                block_daa_score,
            });
    }
}

#[async_trait]
impl KaspaNode for FakeNode {
    async fn clock(&self) -> Result<Clock, NodeError> {
        Ok(Clock {
            virtual_daa_score: 2_000,
            past_median_time: laravel::now().timestamp().as_millisecond(),
        })
    }

    async fn unspent(&self, address: &str) -> Result<Vec<Unspent>, NodeError> {
        Ok(self.unspent.lock().unwrap().get(address).cloned().unwrap_or_default())
    }

    async fn block(&self, _hash: &str) -> Result<Option<Block>, NodeError> {
        Ok(None)
    }

    async fn submit(&self, transaction: Value) -> Result<String, NodeError> {
        if self.refuses.swap(false, Ordering::Relaxed) {
            return Err(NodeError::Refused("script failed".to_owned()));
        }

        let mut submitted = self.submitted.lock().unwrap();
        submitted.push(transaction);

        Ok(format!("{:064x}", 0xbeef_0000_u64 + submitted.len() as u64))
    }
}
