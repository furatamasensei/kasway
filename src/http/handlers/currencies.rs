use laravel::prelude::*;

use crate::models::Currency;

pub async fn index() -> laravel::Result<Json<Vec<Currency>>> {
    Ok(Json(Currency::query().order_by(Currency::id).get().await?))
}
