use laravel::model::{create, update};

use crate::models::{Store, StoreSetup, StoreStatus, User};
use crate::support;

/// Give a new user the store that comes with every account.
pub async fn create_included(user: &mut User) -> laravel::Result<Store> {
    let store = create!(Store {
        user: &*user,
        public_id: support::public_id("store", 12),
        name: "Default store",
        slug: "default",
        status: StoreStatus::Active,
        included: true,
        sellable_countries: Vec::<String>::new(),
    })
    .await?;

    create!(StoreSetup {
        store: &store,
        splits: Vec::new()
    })
    .await?;
    update!(user {
        default_store_id: store.id
    })
    .await?;

    Ok(store)
}
