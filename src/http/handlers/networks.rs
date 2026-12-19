use laravel::prelude::*;
use serde::Serialize;

use crate::config::kasway;

#[derive(Serialize)]
pub struct Network {
    network: &'static str,
    confirmation_policy: &'static str,
    observation_source: &'static str,
    assets: [&'static str; 1],
}

/// The networks Kasway can settle on.
const NETWORKS: [Network; 1] = [Network {
    network: "tn10",
    confirmation_policy: "chain_observation",
    observation_source: "kaspa_node",
    assets: [kasway::ASSET],
}];

pub async fn index() -> Json<[Network; 1]> {
    Json(NETWORKS)
}

pub async fn show(Params(network): Params<String>) -> laravel::Result<Json<Network>> {
    Ok(Json(
        NETWORKS
            .into_iter()
            .find(|known| known.network == network)
            .or_abort(404)?,
    ))
}
