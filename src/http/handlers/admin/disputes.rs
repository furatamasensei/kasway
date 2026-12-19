use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::{CaseState, DisputeCase, EvaluatorEngagement, Invoice, Store, User};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Due,
    Opened,
}

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[validate(max_length(100))]
    search: Option<String>,
    state: Option<CaseState>,
    #[default = Sort::Opened]
    sort: Sort,
    #[default]
    ascending: bool,
    #[default = 20]
    #[validate(between(1, 100))]
    per_page: u64,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Json<Paginator<DisputeCase>>> {
    let column = match filters.sort {
        Sort::Due => DisputeCase::decision_due_at,
        Sort::Opened => DisputeCase::created_at,
    };

    let disputes = DisputeCase::query()
        .with((
            DisputeCase::engagement,
            DisputeCase::invoice.with(Invoice::store.with(Store::user)),
        ))
        .filter(DisputeCase::state.eq_if_some(filters.state))
        .when_some(filters.search.clone(), |query, search| {
            let merchant = Store::user.exists_where(User::email.contains(&search));

            query.filter(
                DisputeCase::public_id.contains(&search)
                    | DisputeCase::invoice
                        .exists_where(Invoice::public_id.contains(&search) | Invoice::store.exists_where(merchant)),
            )
        })
        .order_by(if filters.ascending { column.asc() } else { column.desc() })
        .order_by(DisputeCase::id.desc())
        .paginate(filters.per_page)
        .await?
        .appends(&filters);

    Ok(Json(disputes))
}

pub async fn show(mut dispute_case: DisputeCase) -> laravel::Result<Json<DisputeCase>> {
    dispute_case
        .load((
            DisputeCase::engagement.with(EvaluatorEngagement::profile),
            DisputeCase::invoice.with(Invoice::store.with(Store::user)),
        ))
        .await?;

    Ok(Json(dispute_case))
}
