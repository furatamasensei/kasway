use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("webhook_endpoints", |table| {
            table.id();
            table.foreign_id("store_id").constrained().cascade_on_delete();
            table.text("url");
            table.json("events");
            table.text("secret");
            table.timestamp("paused_at").nullable();
            table.timestamp("secret_rotated_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("webhook_events", |table| {
            table.id();
            table.foreign_id("store_id").constrained().cascade_on_delete();
            table.string("event_type");
            table.string("resource_type");
            table.string("resource_id");
            table.json("payload");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("webhook_deliveries", |table| {
            table.id();
            table.foreign_id("webhook_event_id").constrained().cascade_on_delete();
            table.foreign_id("webhook_endpoint_id").constrained().cascade_on_delete();
            table.string("status").default("pending");
            table.integer("attempts").default(0);
            table.integer("response_status").nullable();
            table.text("response_body").nullable();
            table.text("error").nullable();
            table.boolean("is_replay").default(false);
            table.timestamp("last_attempted_at").nullable();
            table.timestamp("delivered_at").nullable();
            table.timestamps();
        })
        .await
}
