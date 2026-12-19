use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payment_intents", |table| {
            table.id();
            table.foreign_id("invoice_id").unique().constrained().cascade_on_delete();
            table.foreign_id("engagement_id").nullable().references("evaluator_engagements").null_on_delete();
            table.string("public_id").unique();
            table.string("status").default("created");
            table.string("network");
            table.big_integer("amount_sompi");
            table.big_integer("evaluator_fee_sompi").default(0);
            table.string("canonical_hash").length(64).unique();
            table.text("canonical_intent");
            table.text("payment_request_uri");
            table.timestamp("expires_at");
            table.big_integer("capture_time");
            table.string("refund_address").nullable();
            table.string("covenant_version").default("escrow_v2");
            table.string("covenant_state").default("pending");
            table.string("covenant_address").nullable();
            table.string("covenant_build").nullable();
            table.string("script_hash").nullable();
            table.text("redeem_script").nullable();
            table.text("abi").nullable();
            table.string("dispute_address").nullable();
            table.string("dispute_script_hash").nullable();
            table.text("dispute_redeem_script").nullable();
            table.text("dispute_abi").nullable();
            table.json("arbiter_panel");
            table.integer("arbiter_threshold").default(0);
            table.string("tx_id").nullable().index();
            table.string("failure_reason").nullable();
            table.string("dispute_tx_id").nullable();
            table.string("settlement_tx_id").nullable();
            table.timestamp("fetched_at").nullable();
            table.timestamp("submitted_at").nullable();
            table.timestamp("observed_at").nullable();
            table.timestamp("verified_at").nullable();
            table.timestamp("settled_at").nullable();
            table.timestamps();

            table.index(["covenant_state", "capture_time"]);
        })
        .await?;

    tx.schema()
        .create("payment_observations", |table| {
            table.id();
            table.foreign_id("payment_intent_id").constrained().cascade_on_delete();
            table.string("tx_id").index();
            table.string("status");
            table.big_integer("amount");
            table.big_integer("output_index").nullable();
            table.big_integer("block_daa_score").nullable();
            table.big_integer("confirmations").default(0);
            table.json("outputs");
            table.timestamp("settled_at").nullable();
            table.timestamps();

            table.unique(["payment_intent_id", "tx_id"]);
        })
        .await?;

    tx.schema()
        .create("payment_anomalies", |table| {
            table.id();
            table.foreign_id("payment_intent_id").constrained().cascade_on_delete();
            table.string("tx_id");
            table.string("reason");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("indexer_checkpoints", |table| {
            table.id();
            table.string("network");
            table.string("source");
            table.big_integer("virtual_daa_score");
            table.timestamps();

            table.unique(["network", "source"]);
        })
        .await
}
