use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

pub async fn show(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    user.load(User::default_store).await?;

    let mut profile = serde_json::to_value(&user)?;
    profile["is_admin"] = json!(user.is_admin());

    Ok(Json(profile))
}
