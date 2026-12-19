use laravel::prelude::*;

use crate::support::countries::{Country, SUPPORTED};

pub async fn index() -> Json<[Country; 15]> {
    Json(SUPPORTED)
}
