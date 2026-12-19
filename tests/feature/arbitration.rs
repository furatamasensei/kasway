use std::sync::atomic::{AtomicU64, Ordering};

use app::actions::arbitration;
use app::support::{Bytes32, canonical};
use kasway_covenant::KeeperKey;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{self, FakeNode, address, customer, fund, kasway, key, merchant, sign};

fn evaluator() -> KeeperKey {
    key(5)
}

fn public_key(key: &KeeperKey) -> String {
    hex::encode(key.x_only_pubkey())
}

fn sign_terms(key: &KeeperKey, terms: &Value) -> String {
    let mut digest = [0; 32];
    hex::decode_to_slice(canonical::hash(terms), &mut digest).unwrap();

    hex::encode(key.sign_datasig(&digest).unwrap())
}

fn terms(domain: &str, action: &str, fields: Value) -> Value {
    static NONCE: AtomicU64 = AtomicU64::new(1);

    let mut terms = json!({
        "domain": domain,
        "protocolVersion": "1",
        "network": "tn10",
        "action": action,
        "nonce": format!("{:064x}", NONCE.fetch_add(1, Ordering::Relaxed)),
        "expiresAt": laravel::now().plus(1.hour()).timestamp().to_string(),
    });
    terms
        .as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());

    terms
}

fn signed(key: &KeeperKey, terms: Value) -> Value {
    json!({ "signature": sign_terms(key, &terms), "payload": terms })
}

#[laravel::test(app = kasway)]
async fn an_evaluator_decides_a_dispute(app: Application) -> laravel::Result<()> {
    let node = FakeNode::swap_into(&app);
    let (store, token) = support::store().await?;
    let invoice = support::invoice(&app, &store, &token).await;
    let profile_id = arbitration::profile_id(Bytes32(evaluator().x_only_pubkey()));
    let fee = "300000000";

    // The evaluator publishes an offer. Spaces around a value are part of what they signed.
    let fields = json!({
        "profileId": profile_id, "identityKey": public_key(&evaluator()), "messagingKey": public_key(&evaluator()),
        "pseudonym": " Eval One ", "categories": ["electronics"], "languages": ["en"], "policyHash": "11".repeat(32),
        "fee": { "kind": "fixed", "value": fee, "minimumSompi": "1000", "maximumSompi": null },
        "responseSlaSeconds": 3600, "decisionSlaSeconds": 7200, "profileVersion": 1,
    });
    let profile = signed(
        &evaluator(),
        terms("kasway/evaluator-profile/v1", "publish_profile", fields),
    );
    app.post("/api/arbitration/evaluators")
        .json(&profile)
        .await
        .assert_created();
    app.post("/api/arbitration/evaluators")
        .json(&profile)
        .await
        .assert_status(409)
        .assert_json_path("code", "ARBITRATION_NONCE_REPLAY");
    let mut forged = profile.clone();
    forged["payload"]["pseudonym"] = json!("Someone else");
    app.post("/api/arbitration/evaluators")
        .json(&forged)
        .await
        .assert_status(401)
        .assert_json_path("code", "ARBITRATION_INVALID_SIGNATURE");

    for sort in ["newest", "fee", "cases", "resolution_time", "rating"] {
        app.get(format!(
            "/api/arbitration/evaluators?category=electronics&language=en&sort={sort}"
        ))
        .await
        .assert_json_path("data.0.public_id", &profile_id);
    }
    app.get("/api/arbitration/evaluators?category=art")
        .await
        .assert_json_path("total", 0);
    app.get("/api/arbitration/evaluators?max_fee_sompi=5")
        .await
        .assert_json_path("total", 0);

    // They quote the invoice, and all three parties sign the same terms.
    let shared = json!({
        "quoteId": "q1", "profileId": profile_id, "invoiceId": invoice,
        "customerKey": public_key(&customer()), "evaluatorKey": public_key(&evaluator()),
        "caseKeyCommitment": "22".repeat(32), "policyHash": "11".repeat(32), "evidenceFormatHash": "33".repeat(32),
        "feeSompi": fee, "feePayer": "customer", "allowedOutcomes": ["release", "refund"],
        "disputeDeadline": laravel::now().plus(20.minutes()).timestamp().to_string(), "decisionSlaSeconds": 7200,
        "rewardAddress": address(&evaluator()),
    });
    let mut quote = terms("kasway/evaluator-quote/v1", "issue_quote", shared.clone());
    quote["quoteVersion"] = json!(1);
    app.post("/api/arbitration/quotes")
        .json(signed(&evaluator(), quote))
        .await
        .assert_created();

    let mut engagement = terms("kasway/evaluator-engagement/v1", "accept_engagement", shared);
    engagement["engagementId"] = json!("eng1");
    engagement["engagementVersion"] = json!(1);
    engagement["caseId"] = json!("case1");
    engagement["sellerKey"] = json!(public_key(&merchant()));
    engagement["messagingKeys"] = json!({
        "customer": public_key(&customer()), "seller": public_key(&merchant()), "evaluator": public_key(&evaluator()),
    });
    app.post("/api/arbitration/engagements")
        .json(json!({
            "customerSignature": sign_terms(&customer(), &engagement),
            "sellerSignature": sign_terms(&merchant(), &engagement),
            "evaluatorSignature": sign_terms(&evaluator(), &engagement),
            "terms": engagement,
        }))
        .await
        .assert_created()
        .assert_json_path("hash", canonical::hash(&engagement));

    // The customer pays into the escrow, then moves it into the dispute covenant.
    fund(&app, &node, &invoice, &"c1".repeat(32)).await;
    let url = "/api/arbitration/engagements/eng1";
    app.get(url).await.assert_json_path("status", "funded");
    let draft = app
        .post(format!("{url}/dispute-drafts"))
        .json(json!({ "role": "customer" }))
        .await;
    draft.assert_ok();
    let disputed = app
        .post(format!("{url}/disputes"))
        .json(json!({
            "role": "customer",
            "participant_signature": sign(&customer(), draft.json(), "covenant_sighash"),
            "fee_signature": sign(&customer(), draft.json(), "fee_sighash"),
        }))
        .await;
    disputed
        .assert_ok()
        .assert_json_path("covenant_state", "dispute_submitted");
    let dispute_address = disputed.json()["dispute_address"].as_str().unwrap().to_owned();
    let dispute_tx = disputed.json()["dispute_tx_id"].as_str().unwrap().to_owned();
    node.pay(&dispute_address, &dispute_tx, 800_000_000);

    let fields = json!({
        "engagementId": "eng1", "invoiceId": invoice, "caseId": "case1", "openerRole": "customer",
        "openerKey": public_key(&customer()), "openingReasonHash": "44".repeat(32),
        "disputeTxId": dispute_tx, "disputeCovenantAddress": dispute_address,
    });
    app.post("/api/arbitration/cases")
        .json(signed(
            &customer(),
            terms("kasway/dispute-open/v1", "open_case", fields),
        ))
        .await
        .assert_created()
        .assert_json_path("state", "open")
        .assert_json_path("invoice", &invoice);

    // Messages are chained and anchored.
    let url = "/api/arbitration/cases/case1";
    let message = |sequence: i64, previous: Option<String>, role: &str, author: KeeperKey| {
        let fields = json!({
            "messageId": format!("msg{sequence}"), "caseId": "case1", "participantRole": role,
            "senderKey": public_key(&author), "sequence": sequence, "previousMessageHash": previous,
            "payloadHash": "66".repeat(32), "ciphertext": "deadbeef",
        });
        let message = terms("kasway/case-message/v1", "statement", fields);
        let commitment = canonical::hash(&message);
        let mut body = signed(&author, message);
        body["anchor"] = json!({ "chainTxId": "77".repeat(32), "commitment": commitment });

        app.post(format!("{url}/messages")).json(body)
    };
    let first = message(0, None, "customer", customer()).await;
    first.assert_created();
    let head = first.json()["envelope_hash"].as_str().unwrap().to_owned();
    message(1, Some("00".repeat(32)), "evaluator", evaluator())
        .await
        .assert_status(409);
    message(1, Some(head), "evaluator", evaluator()).await.assert_created();
    app.get(format!("{url}/messages")).await.assert_json_count(2);

    // The evaluator commits to a decision before revealing it.
    let decision = json!({
        "domain": "kasway/evaluator-decision/v1", "protocolVersion": "1", "network": "tn10",
        "engagementHash": canonical::hash(&engagement), "caseId": "case1", "outcome": "refund",
        "reasonHash": "99".repeat(32), "salt": "88".repeat(32),
    });
    let fields = json!({
        "caseId": "case1", "evaluatorKey": public_key(&evaluator()),
        "decisionCommitment": canonical::hash(&decision), "chainTxId": "aa".repeat(32),
    });
    app.post(format!("{url}/decision-commitments"))
        .json(signed(
            &evaluator(),
            terms("kasway/evaluator-decision-commit/v1", "commit_decision", fields),
        ))
        .await
        .assert_ok();
    let reveal = |outcome: &str| {
        let fields = json!({
            "caseId": "case1", "evaluatorKey": public_key(&evaluator()), "outcome": outcome,
            "reasonHash": "99".repeat(32), "salt": "88".repeat(32), "chainTxId": "bb".repeat(32),
        });
        let reveal = terms("kasway/evaluator-decision-reveal/v1", "reveal_decision", fields);

        app.post(format!("{url}/decisions")).json(signed(&evaluator(), reveal))
    };
    reveal("release").await.assert_status(422);
    reveal("refund")
        .await
        .assert_ok()
        .assert_json_path("decision_outcome", "refund");

    let payer = address(&customer());
    let draft = app
        .post(format!("{url}/settlement-drafts"))
        .json(json!({ "fee_payer_address": payer }))
        .await;
    draft.assert_ok();
    app.post(format!("{url}/settlements"))
        .json(json!({
            "fee_payer_address": payer,
            "evaluator_signature": sign(&evaluator(), draft.json(), "covenant_sighash"),
            "fee_signature": sign(&customer(), draft.json(), "fee_sighash"),
        }))
        .await
        .assert_ok();
    app.get(url).await.assert_json_path("state", "settled");
    app.get(format!("/api/checkout/invoices/{invoice}"))
        .await
        .assert_json_path("status", "refunded");

    // Only a settled case earns the evaluator a rating.
    let feedback = |id: &str| {
        let fields = json!({
            "feedbackId": id, "caseId": "case1", "authorRole": "customer",
            "authorKey": public_key(&customer()), "score": 5, "tags": ["fast"],
        });
        let feedback = terms("kasway/evaluator-feedback/v1", "submit_feedback", fields);

        app.post(format!("{url}/feedback")).json(signed(&customer(), feedback))
    };
    feedback("f1").await.assert_created();
    feedback("f2").await.assert_status(409);
    app.get(format!("/api/arbitration/evaluators/{profile_id}"))
        .await
        .assert_json_path("pseudonym", " Eval One ")
        .assert_json_path("rating", 5.0)
        .assert_json_path("verified_cases", 1)
        .assert_json_path("refunded_cases", 1);

    Ok(())
}
