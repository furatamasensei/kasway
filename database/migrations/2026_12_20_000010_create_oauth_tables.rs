use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("oauth_clients", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("client_id").unique();
            table.string("name");
            table.json("redirect_uris");
            table.timestamp("revoked_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("oauth_authorization_codes", |table| {
            table.id();
            table.foreign_id("oauth_client_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("store_id").constrained().cascade_on_delete();
            table.string("code_hash").length(64).unique();
            table.text("redirect_uri");
            table.string("code_challenge");
            table.string("code_challenge_method").length(16);
            table.json("scopes");
            table.text("webhook_url").nullable();
            table.timestamp("expires_at");
            table.timestamp("used_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("access_tokens", |table| {
            table
                .foreign_id("store_id")
                .nullable()
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("oauth_client_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.json("scopes").nullable();
        })
        .await
}
