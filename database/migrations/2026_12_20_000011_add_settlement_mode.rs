use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("invoices", |table| {
            table.string("settlement_mode").default("escrow");
        })
        .await?;

    tx.schema()
        .alter("payment_intents", |table| {
            table.string("settlement_mode").default("escrow");
        })
        .await
}
