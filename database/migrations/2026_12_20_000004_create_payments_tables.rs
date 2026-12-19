use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payment_links", |table| {
            table.id();
            table.foreign_id("store_id").constrained().cascade_on_delete();
            table.string("public_id").unique();
            table.string("status").default("active");
            table.string("title");
            table.big_integer("amount");
            table.string("fee_delegation").default("merchant_subsidized");
            table.string("country_code").nullable();
            table.json("metadata").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("invoices", |table| {
            table.id();
            table.foreign_id("store_id").constrained().cascade_on_delete();
            table.foreign_id("payment_link_id").nullable().constrained().null_on_delete();
            table.foreign_id("subscription_id").nullable().constrained().null_on_delete();
            table.foreign_id("subscription_cycle_id").nullable().constrained().null_on_delete();
            table.string("public_id").unique();
            table.string("external_id").nullable();
            table.string("status").default("open");
            table.string("network");
            table.string("asset");
            table.string("payment_address").nullable();
            table.string("payment_reference").unique();
            table.string("fee_delegation");
            table.big_integer("subtotal_amount");
            table.big_integer("service_fee_amount");
            table.big_integer("total_amount");
            table.string("country_code").nullable();
            table.json("metadata").nullable();
            table.timestamp("expires_at");
            table.timestamp("paid_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.timestamps();

            table.unique(["store_id", "external_id"]);
            table.index(["status", "expires_at"]);
            table.index(["store_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("invoice_items", |table| {
            table.id();
            table.foreign_id("invoice_id").constrained().cascade_on_delete();
            table.string("name");
            table.integer("quantity");
            table.big_integer("unit_amount");
            table.big_integer("total_amount");
            table.text("image_url").nullable();
        })
        .await
}
