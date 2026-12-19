use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stores", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("public_id").unique();
            table.string("name");
            table.string("slug");
            table.string("status").default("disabled");
            table.boolean("included").default(false);
            table.string("entitlement").nullable();
            table.string("fallback_policy").default("fail_closed");
            table.json("sellable_countries");
            table.json("metadata").nullable();
            table.timestamps();

            table.unique(["user_id", "slug"]);
        })
        .await?;

    tx.schema()
        .create("store_setups", |table| {
            table.id();
            table.foreign_id("store_id").unique().constrained().cascade_on_delete();
            table.string("main_address").nullable();
            table.boolean("tax_enabled").default(false);
            table.string("tax_address").nullable();
            table.double("tax_percentage").nullable();
            table.boolean("split_enabled").default(false);
            table.json("splits");
            table.string("redirect_url").nullable();
            table.string("webhook_url").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table.foreign_id("default_store_id").nullable().references("stores").null_on_delete();
        })
        .await
}
