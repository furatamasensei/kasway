use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscription_plans", |table| {
            table.id();
            table.foreign_id("store_id").constrained().cascade_on_delete();
            table.string("public_id").unique();
            table.string("external_id").nullable();
            table.string("name");
            table.text("description").nullable();
            table.string("status").default("active");
            table.big_integer("amount");
            table.string("interval_unit");
            table.integer("interval_count");
            table.integer("invoice_expires_in_seconds").default(900);
            table.json("metadata").nullable();
            table.timestamp("archived_at").nullable();
            table.timestamps();

            table.unique(["store_id", "external_id"]);
        })
        .await?;

    tx.schema()
        .create("subscription_customers", |table| {
            table.id();
            table.foreign_id("store_id").constrained().cascade_on_delete();
            table.string("public_id").unique();
            table.string("external_id").nullable();
            table.string("email").nullable();
            table.string("name").nullable();
            table.json("metadata").nullable();
            table.timestamps();

            table.unique(["store_id", "external_id"]);
        })
        .await?;

    tx.schema()
        .create("subscriptions", |table| {
            table.id();
            table.foreign_id("store_id").constrained().cascade_on_delete();
            table.foreign_id("plan_id").references("subscription_plans");
            table.foreign_id("customer_id").references("subscription_customers");
            table.string("public_id").unique();
            table.string("external_id").nullable();
            table.string("status").default("active");
            table.json("plan_snapshot");
            table.timestamp("starts_at");
            table.timestamp("current_period_start");
            table.timestamp("current_period_end");
            table.timestamp("next_billing_at").nullable().index();
            table.timestamp("paused_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.json("metadata").nullable();
            table.timestamps();

            table.unique(["store_id", "external_id"]);
        })
        .await?;

    tx.schema()
        .create("subscription_cycles", |table| {
            table.id();
            table.foreign_id("subscription_id").constrained().cascade_on_delete();
            table.string("public_id").unique();
            table.string("status").default("pending").index();
            table.timestamp("period_start");
            table.timestamp("period_end");
            table.timestamp("due_at");
            table.integer("attempts").default(0);
            table.timestamp("past_due_at").nullable();
            table.timestamps();

            table.unique(["subscription_id", "period_start"]);
        })
        .await
}
