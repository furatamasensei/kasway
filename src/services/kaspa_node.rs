use std::time::Duration;

use async_trait::async_trait;
use futures_util::{SinkExt, StreamExt};
use kasway_covenant::Utxo;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::errors::Status;
use serde_json::{Value, json};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::{self, Message};

use crate::config::kasway::Covenant;

const TIMEOUT: Duration = Duration::from_secs(20);
const REQUEST_ID: u64 = 1;

/// What Kasway asks of a Kaspa node. Laravel has no blockchain client.
#[async_trait]
pub trait KaspaNode: Send + Sync {
    async fn clock(&self) -> Result<Clock, NodeError>;

    /// The unspent outputs at an address.
    async fn unspent(&self, address: &str) -> Result<Vec<Unspent>, NodeError>;

    /// A block and its transactions, or `None` when the node doesn't know it.
    async fn block(&self, hash: &str) -> Result<Option<Block>, NodeError>;

    /// Broadcast a signed transaction and return its ID.
    async fn submit(&self, transaction: Value) -> Result<String, NodeError>;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    pub virtual_daa_score: i64,
    /// Consensus time in milliseconds. It trails the wall clock, and lock times are checked against it.
    pub past_median_time: i64,
}

#[derive(Clone, Debug)]
pub struct Unspent {
    pub transaction_id: String,
    pub index: u32,
    pub amount: i64,
    pub block_daa_score: Option<i64>,
}

impl Unspent {
    pub fn utxo(&self) -> Option<Utxo> {
        let mut transaction_id = [0; 32];
        hex::decode_to_slice(&self.transaction_id, &mut transaction_id).ok()?;

        Some(Utxo {
            transaction_id,
            index: self.index,
            value: self.amount.try_into().ok()?,
        })
    }
}

#[derive(Clone, Debug)]
pub struct Block {
    pub daa_score: i64,
    pub transactions: Vec<BlockTransaction>,
}

#[derive(Clone, Debug)]
pub struct BlockTransaction {
    pub id: String,
    pub payload: Vec<u8>,
}

#[derive(Debug, thiserror::Error, Status)]
pub enum NodeError {
    #[error("No Kaspa node is configured.")]
    #[status(503)]
    NotConfigured,

    #[error("The Kaspa node can't be reached.")]
    #[status(503)]
    Unreachable(#[source] Box<tungstenite::Error>),

    #[error("The Kaspa node didn't answer in time.")]
    #[status(503)]
    TimedOut,

    #[error("The Kaspa node refused the request: {0}")]
    #[status(502)]
    Refused(String),

    #[error("The Kaspa node's answer has no `{0}`.")]
    #[status(502)]
    Incomplete(&'static str),
}

impl From<tungstenite::Error> for NodeError {
    fn from(error: tungstenite::Error) -> Self {
        Self::Unreachable(Box::new(error))
    }
}

/// Talks to the node's wRPC JSON listener (18110 on mainnet, 18210 on testnet-10).
pub struct WrpcNode {
    url: Option<String>,
}

#[singleton(as = dyn KaspaNode)]
async fn kaspa_node(config: Section<Covenant>) -> laravel::Result<WrpcNode> {
    Ok(WrpcNode {
        url: config.node_url.clone(),
    })
}

impl WrpcNode {
    async fn call(&self, method: &str, params: Value) -> Result<Value, NodeError> {
        tokio::time::timeout(TIMEOUT, self.exchange(method, params))
            .await
            .map_err(|_| NodeError::TimedOut)?
    }

    async fn exchange(&self, method: &str, params: Value) -> Result<Value, NodeError> {
        let url = self.url.as_deref().ok_or(NodeError::NotConfigured)?;
        let (mut socket, _) = connect_async(url).await?;
        let request = json!({ "id": REQUEST_ID, "method": method, "params": params });

        socket.send(Message::text(request.to_string())).await?;

        while let Some(message) = socket.next().await {
            let answer: Value = match message? {
                Message::Text(text) => serde_json::from_str(&text).unwrap_or_default(),
                Message::Binary(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
                _ => continue,
            };

            // Notifications share the socket and carry no ID.
            if answer["id"].as_u64() != Some(REQUEST_ID) {
                continue;
            }

            if !answer["error"].is_null() {
                return Err(NodeError::Refused(answer["error"].to_string()));
            }

            return Ok(answer["params"].clone());
        }

        Err(tungstenite::Error::ConnectionClosed.into())
    }
}

#[async_trait]
impl KaspaNode for WrpcNode {
    async fn clock(&self) -> Result<Clock, NodeError> {
        let info = self.call("getBlockDagInfo", json!({})).await?;

        Ok(Clock {
            virtual_daa_score: integer(&info["virtualDaaScore"]).ok_or(NodeError::Incomplete("virtualDaaScore"))?,
            past_median_time: integer(&info["pastMedianTime"]).ok_or(NodeError::Incomplete("pastMedianTime"))?,
        })
    }

    async fn unspent(&self, address: &str) -> Result<Vec<Unspent>, NodeError> {
        let answer = self
            .call("getUtxosByAddresses", json!({ "addresses": [address] }))
            .await?;
        let entries = answer["entries"].as_array().ok_or(NodeError::Incomplete("entries"))?;

        Ok(entries
            .iter()
            .filter_map(|entry| {
                Some(Unspent {
                    transaction_id: entry["outpoint"]["transactionId"].as_str()?.to_lowercase(),
                    index: integer(&entry["outpoint"]["index"])?.try_into().ok()?,
                    amount: integer(&entry["utxoEntry"]["amount"]).filter(|amount| *amount > 0)?,
                    block_daa_score: integer(&entry["utxoEntry"]["blockDaaScore"]),
                })
            })
            .collect())
    }

    async fn block(&self, hash: &str) -> Result<Option<Block>, NodeError> {
        let answer = match self
            .call("getBlock", json!({ "hash": hash, "includeTransactions": true }))
            .await
        {
            // An unknown hash is an RPC error, not an empty answer.
            Err(NodeError::Refused(message)) if message.to_lowercase().contains("not found") => return Ok(None),
            answer => answer?,
        };
        let block = &answer["block"];
        let transactions = block["transactions"]
            .as_array()
            .ok_or(NodeError::Incomplete("transactions"))?;

        Ok(Some(Block {
            daa_score: integer(&block["header"]["daaScore"]).ok_or(NodeError::Incomplete("daaScore"))?,
            transactions: transactions
                .iter()
                .filter_map(|transaction| {
                    Some(BlockTransaction {
                        id: transaction["verboseData"]["transactionId"].as_str()?.to_lowercase(),
                        payload: hex::decode(transaction["payload"].as_str().unwrap_or_default()).ok()?,
                    })
                })
                .collect(),
        }))
    }

    async fn submit(&self, transaction: Value) -> Result<String, NodeError> {
        let answer = self.call("submitTransaction", transaction).await?;

        answer["transactionId"]
            .as_str()
            .map(str::to_owned)
            .ok_or(NodeError::Incomplete("transactionId"))
    }
}

/// The node sends 64-bit integers as either numbers or strings.
fn integer(value: &Value) -> Option<i64> {
    value.as_i64().or_else(|| value.as_str()?.parse().ok())
}
