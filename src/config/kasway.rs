use std::str::FromStr;

use laravel::config::{Config, Section};

use crate::support::Bytes32;

/// The only asset Kasway settles.
pub const ASSET: &str = "KAS";

const PLACEHOLDER_FEE_ADDRESS: &str = "kaspatest:platformfeeaddr00000";

#[derive(Clone, Section)]
pub struct Payments {
    #[env("KASPA_NETWORK", default = "tn10")]
    pub network: String,

    #[env("KASWAY_PLATFORM_FEE_BPS", default = 200)]
    pub platform_fee_bps: i64,

    #[env("KASWAY_PLATFORM_FEE_FLAT_SOMPI", default = 0)]
    pub platform_fee_flat_sompi: i64,

    #[env("KASWAY_PLATFORM_FEE_ADDRESS", default = "kaspatest:platformfeeaddr00000")]
    pub platform_fee_address: String,

    #[env("KASWAY_MIN_INVOICE_SOMPI", default = 200_000_000)]
    pub minimum_sompi: i64,

    /// Ed25519 seed that signs payment intents. Local development falls back to a fixed seed.
    #[env("KPR1_SIGNING_SEED")]
    pub signing_seed: Option<Bytes32>,

    #[env("KPR1_SIGNING_KEY_ID", default = "kpr1-key-1")]
    pub signing_key_id: String,
}

#[derive(Clone, Section)]
pub struct Covenant {
    /// The websocket URL of a Kaspa node's wRPC **JSON** listener.
    #[env("KASPA_NODE_URL")]
    pub node_url: Option<String>,

    /// How long a customer can dispute before the payment is captured.
    #[env("COVENANT_CAPTURE_WINDOW_SECS", default = 1800)]
    pub capture_window_seconds: i64,

    #[env("COVENANT_KEEPER_MIN_FEE_SOMPI", default = 2_000_000)]
    pub miner_fee_sompi: u64,

    /// Signs the keeper's own fee input, never anything that moves escrowed value.
    #[env("COVENANT_KEEPER_FEE_SECRET")]
    pub keeper_secret: Option<Bytes32>,

    /// The transitional 1-of-1 arbiter, refused in production.
    #[env("COVENANT_ARBITER_SECRET")]
    pub arbiter_secret: Option<Bytes32>,

    #[env("COVENANT_ARBITER_PANEL", default = Panel::default())]
    pub arbiter_panel: Panel,

    #[env("COVENANT_ARBITER_THRESHOLD", default = 1)]
    pub arbiter_threshold: u32,
}

/// Arbiter public keys separated by commas. A malformed key stops the app from booting.
#[derive(Clone, Default)]
pub struct Panel(pub Vec<Bytes32>);

impl FromStr for Panel {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value
            .split(',')
            .filter(|key| !key.trim().is_empty())
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

#[derive(Clone, Section)]
pub struct Access {
    #[env("ADMIN_EMAILS", separator = ",")]
    pub admin_emails: Vec<String>,

    #[env("INTERNAL_API_TOKEN")]
    pub internal_token: Option<String>,

    /// Where the dashboard runs, for redirects after social login.
    #[env("FRONTEND_URL", default = "http://localhost:3000")]
    pub frontend_url: String,
}

impl Payments {
    pub fn signing_seed(&self) -> [u8; 32] {
        self.signing_seed.as_ref().map_or([7; 32], |seed| seed.0)
    }
}

/// Refuse to boot a production app whose trust anchors are missing or self-appointed.
pub fn validate_for_production(config: &Config) -> laravel::Result<()> {
    if !config.app.env.is_production() {
        return Ok(());
    }

    let payments = config.section::<Payments>();
    let covenant = config.section::<Covenant>();
    let access = config.section::<Access>();

    let panel_size = covenant.arbiter_panel.0.len();
    let own_arbiter = covenant
        .arbiter_secret
        .as_ref()
        .and_then(|secret| kasway_covenant::KeeperKey::from_secret_bytes(&secret.0).ok())
        .map(|key| Bytes32(key.x_only_pubkey()));

    let problem = if payments.signing_seed.is_none() {
        "KPR1_SIGNING_SEED must be set"
    } else if payments.platform_fee_address == PLACEHOLDER_FEE_ADDRESS {
        "KASWAY_PLATFORM_FEE_ADDRESS must be set"
    } else if panel_size == 0 {
        "COVENANT_ARBITER_PANEL must list independent arbiters"
    } else if own_arbiter.is_some_and(|own| covenant.arbiter_panel.0.contains(&own)) {
        "COVENANT_ARBITER_PANEL must not contain Kasway's own arbiter key"
    } else if !(1..=panel_size).contains(&(covenant.arbiter_threshold as usize)) {
        "COVENANT_ARBITER_THRESHOLD must be between 1 and the panel size"
    } else if access.internal_token.as_deref().is_none_or(|token| token.len() < 32) {
        "INTERNAL_API_TOKEN must be at least 32 characters"
    } else {
        return Ok(());
    };

    Err(laravel::Error::msg(format!(
        "the production configuration is unsafe: {problem}"
    )))
}
