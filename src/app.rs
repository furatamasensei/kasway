use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::Timeout;
use laravel::prelude::*;
use laravel::{Application, model};
use serde_json::json;

use crate::actions::arbitration::ArbitrationError;
use crate::config::kasway;
use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;
use crate::support::CheckoutError;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(laravel::inertia::middleware(HandleInertiaRequests));
            });
            middleware.api(|api| {
                api.append(Timeout::after(30.seconds()));
            });
        })
        .with_errors(|errors, _| {
            errors.render(|error: &CheckoutError, _, status| {
                Some(
                    (
                        status,
                        Json(json!({ "message": error.to_string(), "code": error.code() })),
                    )
                        .into_response(),
                )
            });
            errors.render(|error: &ArbitrationError, _, status| {
                Some(
                    (
                        status,
                        Json(json!({ "message": error.to_string(), "code": error.code() })),
                    )
                        .into_response(),
                )
            });
        })
        .booted(async |app| kasway::validate_for_production(app.config()))
}

pub fn create() -> Application {
    configure().create()
}
