use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Currency, CurrencyKind};

#[seeder(default)]
pub async fn database() -> laravel::Result<()> {
    for (kind, code, name, symbol) in [
        (CurrencyKind::Crypto, "KAS", "Kaspa", "KAS"),
        (CurrencyKind::Fiat, "USD", "US Dollar", "$"),
        (CurrencyKind::Fiat, "IDR", "Indonesian Rupiah", "Rp"),
    ] {
        Currency::update_or_create(
            Currency::code.eq(code),
            create!(Currency {
                kind,
                code,
                name,
                symbol
            }),
        )
        .await?;
    }

    Ok(())
}
