//! A covenant finalized by the released compiler must stay spendable by later
//! builds. The fixture is a full artifact (redeem bytecode + ABI) captured from
//! silverscript 1.0.0 / kaspa a41a333; do not regenerate it. If a future
//! dependency change stops `Contract::from_parts` from accepting it, or changes
//! the derived address or entrypoint encoding, this test fails on purpose.

use kasway_covenant::{covenant_address, covenant_script_hash, Contract, Prefix};
use silverscript_abi::ArtifactValue;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex"))
        .collect()
}

#[test]
fn frozen_v1_0_0_artifact_stays_spendable() {
    let raw = include_str!("fixtures/escrow_v2_v1_0_0.json");
    let v: serde_json::Value = serde_json::from_str(raw).expect("fixture json");

    let contract = Contract::from_parts(
        v["name"].as_str().unwrap(),
        unhex(v["bytecode_hex"].as_str().unwrap()),
        v["abi_json"].as_str().unwrap(),
    )
    .expect("frozen artifact must still parse and verify");

    assert_eq!(
        covenant_address(&contract, Prefix::Testnet).unwrap().to_string(),
        v["address"].as_str().unwrap(),
        "P2SH address changed for the frozen artifact"
    );
    assert_eq!(
        hex(&covenant_script_hash(&contract)),
        v["script_hash_hex"].as_str().unwrap(),
        "script hash changed for the frozen artifact"
    );

    let sig = contract
        .sig_script(
            v["entry"].as_str().unwrap(),
            vec![ArtifactValue::Bytes(vec![7u8; 65])],
        )
        .expect("entrypoint sigscript encoding changed");
    assert_eq!(hex(&sig), v["sig_script_hex"].as_str().unwrap());
}
