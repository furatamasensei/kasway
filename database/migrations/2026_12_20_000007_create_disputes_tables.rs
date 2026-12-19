use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("dispute_cases", |table| {
            table.id();
            table.string("public_id").unique();
            table.foreign_id("engagement_id").unique().references("evaluator_engagements").cascade_on_delete();
            table.foreign_id("invoice_id").unique().constrained().cascade_on_delete();
            table.string("state").default("open").index();
            table.string("opener_role");
            table.string("opener_key").length(64);
            table.string("opening_reason_hash").length(64);
            table.string("opening_payload_hash").length(64);
            table.string("opening_signature").length(128);
            table.string("dispute_tx_id");
            table.string("dispute_address");
            table.string("decision_commitment").length(64).nullable();
            table.string("decision_commit_tx_id").nullable();
            table.string("decision_outcome").nullable();
            table.string("decision_reason_hash").length(64).nullable();
            table.string("decision_salt").length(64).nullable();
            table.string("decision_signature").length(128).nullable();
            table.string("decision_reveal_tx_id").nullable();
            table.string("settlement_tx_id").nullable();
            table.timestamp("decision_due_at");
            table.timestamp("settled_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("dispute_messages", |table| {
            table.id();
            table.foreign_id("case_id").references("dispute_cases").cascade_on_delete();
            table.string("public_id").unique();
            table.integer("sequence");
            table.string("previous_hash").length(64).nullable();
            table.string("sender_role");
            table.string("sender_key").length(64);
            table.string("payload_hash").length(64);
            table.long_text("ciphertext");
            table.string("envelope_hash").length(64).unique();
            table.string("signature").length(128);
            table.string("anchor_tx_id");
            table.string("anchor_block_hash").nullable();
            table.string("anchor_status").default("submitted");
            table.big_integer("anchor_daa_score").nullable();
            table.timestamp("created_at");

            table.unique(["case_id", "sequence"]);
        })
        .await?;

    tx.schema()
        .create("evaluator_feedback", |table| {
            table.id();
            table.string("public_id").unique();
            table.foreign_id("case_id").references("dispute_cases").cascade_on_delete();
            table.foreign_id("profile_id").references("evaluator_profiles");
            table.string("author_role");
            table.string("author_key").length(64);
            table.integer("score");
            table.json("tags");
            table.string("commitment").length(64);
            table.string("signature").length(128);
            table.timestamp("created_at");

            table.unique(["case_id", "author_role"]);
        })
        .await
}
