use laravel::auth::Auth;
use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};
use laravel::inertia::{self, Props, props};

use crate::config::kasway::Access;
use crate::models::{Store, StorePolicy, User};
use crate::support::canonical;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        Ok(props! {
            app_name => laravel::config().app.name.clone(),
        })
    }
}

/// Guards everything under `/stores/{store}`, so no handler there can forget to check the owner.
#[middleware]
pub async fn ensure_owns_store(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let store: Store = request.model("store").await?;
    auth.authorize(StorePolicy::manage, &store).await?;

    Ok(next.run(request).await)
}

#[middleware]
pub async fn ensure_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let is_admin = auth.user().await?.is_some_and(|user| user.is_admin());
    laravel::abort_if(!is_admin, 403)?;

    Ok(next.run(request).await)
}

/// For Kasway's own operators and services, which share a secret instead of having accounts.
#[middleware]
pub async fn ensure_internal(access: Section<Access>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(expected) = &access.internal_token else {
        laravel::abort!(503, "Internal access isn't configured.");
    };
    let given = request
        .bearer_token()
        .or_else(|| request.header("x-internal-api-token"))
        .unwrap_or_default();

    // Comparing hashes keeps response times from revealing how much of a guess was right.
    laravel::abort_if(canonical::sha256(given) != canonical::sha256(expected), 401)?;

    Ok(next.run(request).await)
}
