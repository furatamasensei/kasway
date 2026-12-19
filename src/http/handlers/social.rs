use laravel::auth::social::{self, Provider};
use laravel::config::Section;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use url::form_urlencoded;

use crate::actions::stores;
use crate::config::kasway::Access;
use crate::http::guards;
use crate::models::User;

pub async fn redirect() -> laravel::Result<Redirect> {
    social::redirect(Provider::GOOGLE)
}

/// Sign the user in and send them back to the dashboard with a token.
///
/// The token travels in the URL fragment, which browsers never send to a server or a log.
pub async fn callback(access: Section<Access>) -> laravel::Result<Redirect> {
    let back = |pairs: &[(&str, &str)]| {
        let query = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(pairs)
            .finish();

        Redirect::to(format!(
            "{}/auth/callback#{query}",
            access.frontend_url.trim_end_matches('/')
        ))
    };

    let profile = match social::user(Provider::GOOGLE).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(back(&[("error", "cancelled")])),
        Err(error) => return Err(error.into()),
    };

    let Some(user) = find_or_create_user(&profile).await? else {
        return Ok(back(&[("error", "unverified_email")]));
    };
    let token = guards::issue_token(&user).await?;

    Ok(back(&[
        ("token", token.as_str()),
        ("onboarded", if user.onboarded { "true" } else { "false" }),
    ]))
}

async fn find_or_create_user(profile: &social::User) -> laravel::Result<Option<User>> {
    let linked = User::first_where(User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id)).await?;

    if linked.is_some() {
        return Ok(linked);
    }

    let Some(email) = profile.verified_email().map(str::to_lowercase) else {
        return Ok(None);
    };

    if let Some(mut user) = User::first_where(User::email.eq(&email)).await? {
        // Whoever registered this address never proved they own it, so their password must stop working.
        if user.email_verified_at.is_none() {
            update!(user {
                password: None,
                email_verified_at: laravel::now()
            })
            .await?;
            user.tokens().delete().await?;
        }

        if user.provider.is_none() {
            update!(user {
                provider: &profile.provider,
                provider_id: &profile.id
            })
            .await?;
        }

        return Ok(Some(user));
    }

    db::transaction(async |_| {
        let mut user = create!(User {
            name: profile.name.as_deref().unwrap_or(&email),
            email: &email,
            email_verified_at: laravel::now(),
            provider: &profile.provider,
            provider_id: &profile.id,
        })
        .await?;
        stores::create_included(&mut user).await?;

        Ok(Some(user))
    })
    .await
}
