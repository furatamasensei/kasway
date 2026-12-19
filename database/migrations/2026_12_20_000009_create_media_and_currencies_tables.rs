use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("path");
            table.string("kind");
            table.big_integer("size");
            table.integer("width").nullable();
            table.integer("height").nullable();
            table.double("duration").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("currencies", |table| {
            table.id();
            table.string("type");
            table.string("code").unique();
            table.string("name");
            table.string("symbol");
            table.string("country").nullable();
            table.string("locale").nullable();
            table.timestamps();
        })
        .await
}
