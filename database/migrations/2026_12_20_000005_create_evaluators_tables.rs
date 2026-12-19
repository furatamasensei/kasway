use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("evaluator_profiles", |table| {
            table.id();
            table.string("public_id").unique();
            table.string("identity_key").length(64).unique();
            table.string("messaging_key").length(64);
            table.string("pseudonym").length(80);
            table.json("categories");
            table.json("languages");
            table.string("policy_hash").length(64);
            table.string("fee_kind");
            table.big_integer("fee_value");
            table.big_integer("minimum_fee_sompi");
            table.big_integer("maximum_fee_sompi").nullable();
            table.big_integer("listed_fee_sompi");
            table.big_integer("response_sla_seconds");
            table.big_integer("decision_sla_seconds");
            table.text("bond_reference").nullable();
            table.big_integer("version");
            table.timestamp("expires_at");
            table.string("payload_hash").length(64);
            table.string("signature").length(128);
            table.big_integer("verified_cases").default(0);
            table.big_integer("ratings").default(0);
            table.double("customer_average").nullable();
            table.double("seller_average").nullable();
            table.double("rating").default(0);
            table.double("median_response_seconds").nullable();
            table.double("median_resolution_seconds").nullable();
            table.double("sla_completion_rate").nullable();
            table.big_integer("released_cases").default(0);
            table.big_integer("refunded_cases").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("evaluator_quotes", |table| {
            table.id();
            table.string("public_id").unique();
            table.foreign_id("profile_id").references("evaluator_profiles");
            table.foreign_id("invoice_id").constrained().cascade_on_delete();
            table.string("customer_key").length(64);
            table.string("case_key_commitment").length(64);
            table.big_integer("fee_sompi");
            table.big_integer("fee_bps").nullable();
            table.big_integer("fee_cap_sompi").nullable();
            table.string("reward_address");
            table.string("policy_hash").length(64);
            table.string("evidence_format_hash").length(64);
            table.json("allowed_outcomes");
            table.string("dispute_deadline");
            table.big_integer("decision_sla_seconds");
            table.string("backup_evaluator_key").length(64).nullable();
            table.big_integer("version");
            table.string("status").default("open");
            table.timestamp("expires_at");
            table.string("payload_hash").length(64);
            table.string("signature").length(128);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("evaluator_engagements", |table| {
            table.id();
            table.string("public_id").unique();
            table.string("case_id").unique();
            table.foreign_id("invoice_id").unique().constrained().cascade_on_delete();
            table.foreign_id("quote_id").unique().references("evaluator_quotes");
            table.foreign_id("profile_id").references("evaluator_profiles");
            table.string("customer_key").length(64);
            table.string("seller_key").length(64);
            table.string("evaluator_key").length(64);
            table.big_integer("fee_sompi");
            table.string("reward_address");
            table.timestamp("dispute_deadline");
            table.big_integer("decision_sla_seconds");
            table.text("terms");
            table.string("hash").length(64).unique();
            table.string("customer_signature").length(128);
            table.string("seller_signature").length(128);
            table.string("evaluator_signature").length(128);
            table.string("status").default("accepted");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("arbitration_nonces", |table| {
            table.id();
            table.string("signer_key").length(64);
            table.string("nonce").length(64);
            table.timestamp("created_at");

            table.unique(["signer_key", "nonce"]);
        })
        .await
}
