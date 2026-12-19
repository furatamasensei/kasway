use laravel::http::Created;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::signed;
use crate::actions::arbitration;
use crate::models::EvaluatorProfile;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Newest,
    Fee,
    Cases,
    ResolutionTime,
    Rating,
}

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    category: Option<String>,
    language: Option<String>,
    max_fee_sompi: Option<i64>,
    #[default = Sort::Newest]
    sort: Sort,
    #[default = 50]
    #[validate(between(1, 100))]
    per_page: u64,
}

/// The evaluators whose offers are still valid.
pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Json<Paginator<EvaluatorProfile>>> {
    let profiles = EvaluatorProfile::query()
        .filter(EvaluatorProfile::expires_at.gt(laravel::now()))
        .when_some(filters.category.clone(), |query, category| {
            query.filter(EvaluatorProfile::categories.json_contains(category))
        })
        .when_some(filters.language.clone(), |query, language| {
            query.filter(EvaluatorProfile::languages.json_contains(language))
        })
        .when_some(filters.max_fee_sompi, |query, fee| {
            query.filter(EvaluatorProfile::listed_fee_sompi.le(fee))
        });

    let profiles = match filters.sort {
        Sort::Newest => profiles.order_by(EvaluatorProfile::created_at.desc()),
        Sort::Fee => profiles.order_by(EvaluatorProfile::listed_fee_sompi),
        Sort::Cases => profiles.order_by(EvaluatorProfile::verified_cases.desc()),
        Sort::ResolutionTime => profiles.order_by(EvaluatorProfile::median_resolution_seconds),
        Sort::Rating => profiles.order_by(EvaluatorProfile::rating.desc()),
    };

    let profiles = profiles
        .order_by(EvaluatorProfile::id.desc())
        .paginate(filters.per_page)
        .await?
        .appends(&filters);

    Ok(Json(profiles))
}

pub async fn store(request: Request) -> laravel::Result<Created<EvaluatorProfile>> {
    Ok(Created(arbitration::publish_profile(&signed(&request)?).await?))
}

pub async fn show(evaluator_profile: EvaluatorProfile) -> Json<EvaluatorProfile> {
    Json(evaluator_profile)
}
